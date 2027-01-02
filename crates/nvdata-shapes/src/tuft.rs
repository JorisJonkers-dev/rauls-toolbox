// SPDX-License-Identifier: GPL-3.0-only
//! A tuft of grass from its flat picture.
//!
//! Each corner of a blade stays where the picture has it, to the right and up. Only its place in the depth is new. So from the
//! front the tuft has the outline of the picture, whatever is done to the depth, and that is what makes it the plant that a
//! player knows. A blade has few corners, so the outline is not exact: at least `LEAST_COVERED` of what is seen in the picture
//! is covered, and a pointed tip reaches a little past the end of its blade.

use crate::blades::{Blade, Wanted, bundle, find};
use crate::chance::{Chance, spread};
use crate::mask::{FINEST, Mask, Piece, is_block};
use crate::picture::{Picture, Reason};
use crate::ribbon::{FEWEST_STEPS, MOST_STEPS, Measured, Ribbon, mark};
use crate::shape::{Corner, Shape, facing};
use crate::vector::{Flat, Solid, cross, length, minus, mix, number, plus, short, times, unit};
use crate::web::{Web, ground, rows};

/// A picture with more blades than this keeps its cards.
pub const MOST_FOUND: usize = 40;
/// A tuft has at most so many blades. When the picture has more, some of them share one.
pub const MOST_BLADES: usize = 12;
/// A tuft has at most so many triangles.
pub const MOST_TRIANGLES: usize = 90;
/// At most so many loose pieces, such as flowers, have a small card each.
const MOST_LOOSE: usize = 6;
/// A tuft covers at least this share of what is seen in the picture.
const LEAST_COVERED: f64 = 0.95;
/// A blade is at most so many times as long as the longer side of its card. Beyond that it winds more than a ribbon can.
const LONGEST: f64 = 4.0;

/// A solid tuft.
#[derive(Debug, Clone, PartialEq)]
pub struct Tuft {
    /// Its corners and triangles.
    pub shape: Shape,
    /// How many blades and branches the picture has.
    pub blades: usize,
    /// Which share of what is seen in the picture the blades and the loose cards cover from the front.
    pub covered: f32,
}

/// Makes blades of the picture of a tuft that is drawn on a card of this size: how wide, and how high.
///
/// It replaces all the cards that stand in each other with this picture. It is as deep as wide.
///
/// # Errors
/// The reason why the picture has to keep its cards.
pub fn tuft(picture: &Picture<'_>, size: [f32; 2]) -> Result<Tuft, Reason> {
    let mask = Mask::of(picture, size, FINEST)?;
    let [lowest, highest] = rows(&mask);
    let height = f64::from(lowest - highest + 1);
    let filled = mask.filled().count();
    let pieces = mask.pieces(true);
    if is_block(&pieces.all, filled) {
        return Err(Reason::OneBlock);
    }
    let ground = ground(&mask);
    let is_loose = |piece: &Piece| {
        piece.to[1] < ground && f64::from(piece.to[1] - piece.from[1] + 1) < height * 0.25
    };
    let loose: Vec<Piece> = pieces.all.iter().copied().filter(is_loose).collect();
    if loose.len() > MOST_FOUND {
        return Err(Reason::TooManyBlades);
    }
    let web = Web::of(&mask, &pieces);
    let is_blade = |node: usize| !is_loose(&pieces.all[pieces.of[web.nodes[node].cell] as usize]);
    let wanted = Wanted {
        height,
        most: MOST_FOUND,
        is_grass: true,
    };
    let found = find(&mask, &web, is_blade, wanted);
    if found.has_more {
        return Err(Reason::TooManyBlades);
    }
    let found = found.blades;
    if let [one] = &found[..]
        && one.width > height * 0.5
    {
        return Err(Reason::OneBlock);
    }
    let longest = f64::from(mask.wide.max(mask.high)) * LONGEST;
    if found
        .iter()
        .any(|blade| number(blade.line.len()) * web.step > longest)
    {
        return Err(Reason::OutlineLost);
    }
    let count = found.len();
    let mut blades = bundle(&mask, found, MOST_BLADES);
    let measured = measure(&mask, &web, &mut blades);
    let loose = cards(loose);
    let forms = Budget::spend(&measured, loose.len());
    let ribbons: Vec<Ribbon> = measured
        .iter()
        .zip(&forms)
        .map(|(blade, form)| blade.ribbon(form.steps))
        .collect();
    let covered = covered(&mask, &ribbons, &loose) / number(filled);
    if covered < LEAST_COVERED {
        return Err(Reason::OutlineLost);
    }
    let depth = Depth::of(&blades, height, mask.seed());
    let mut maker = Maker {
        mask: &mask,
        shape: Shape::default(),
        lowest: f64::from(lowest + 1),
    };
    for (number, ribbon) in ribbons.iter().enumerate() {
        maker.blade(ribbon, forms[number].is_folded, &depth.leans[number]);
    }
    for (number, card) in loose.iter().enumerate() {
        let chance = Chance::new(depth.seed, 1000 + number as u64);
        maker.loose(*card, depth.near(&blades, card.middle()), chance);
    }
    Ok(Tuft {
        shape: maker.shape,
        blades: count,
        covered: short(covered),
    })
}

/// A loose piece, or several, on one small card: its upper left and its lower right corner.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Loose {
    from: Flat,
    to: Flat,
}

impl Loose {
    fn middle(&self) -> Flat {
        mix(self.from, self.to, 0.5)
    }

    fn area(&self) -> f64 {
        let [wide, high] = minus(self.to, self.from);
        wide * high
    }

    fn with(&self, other: &Self) -> Self {
        Self {
            from: [
                self.from[0].min(other.from[0]),
                self.from[1].min(other.from[1]),
            ],
            to: [self.to[0].max(other.to[0]), self.to[1].max(other.to[1])],
        }
    }
}

/// The small cards of the loose pieces. When there are too many, those come together that waste least.
fn cards(pieces: Vec<Piece>) -> Vec<Loose> {
    let card = |piece: Piece| Loose {
        from: piece.from.map(f64::from),
        to: piece.to.map(|side| f64::from(side) + 1.0),
    };
    let mut cards: Vec<Loose> = pieces.into_iter().map(card).collect();
    while cards.len() > MOST_LOOSE {
        let mut best = (0, 1, f64::INFINITY);
        for one in 0..cards.len() {
            for other in one + 1..cards.len() {
                let both = cards[one].with(&cards[other]).area();
                let waste = both - cards[one].area() - cards[other].area();
                if waste < best.2 {
                    best = (one, other, waste);
                }
            }
        }
        let other = cards.remove(best.1);
        cards[best.0] = cards[best.0].with(&other);
    }
    cards
}

/// What a blade gets of the triangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Form {
    steps: usize,
    is_folded: bool,
    is_pointed: bool,
}

impl Form {
    fn triangles(&self) -> usize {
        (self.steps * 2 - usize::from(self.is_pointed)) * (1 + usize::from(self.is_folded))
    }
}

/// Shares the triangles out among the blades.
struct Budget<'a> {
    blades: &'a [Measured],
    forms: Vec<Form>,
    left: usize,
}

impl<'a> Budget<'a> {
    /// First steps for the blades that are bent much, then folds for the wide ones, then more steps.
    fn spend(blades: &'a [Measured], loose: usize) -> Vec<Form> {
        let form = |blade: &Measured| Form {
            steps: FEWEST_STEPS,
            is_folded: false,
            is_pointed: blade.ribbon(FEWEST_STEPS).is_pointed,
        };
        let forms: Vec<Form> = blades.iter().map(form).collect();
        let used = loose * 2 + forms.iter().map(Form::triangles).sum::<usize>();
        let left = MOST_TRIANGLES.saturating_sub(used);
        let mut budget = Self {
            blades,
            forms,
            left,
        };
        budget.add_steps(2.0);
        let mut widest: Vec<usize> = (0..blades.len()).collect();
        widest.sort_by(|one, other| {
            let widths = blades[*other].width.total_cmp(&blades[*one].width);
            widths.then(one.cmp(other))
        });
        for blade in widest {
            budget.buy(
                blade,
                Form {
                    is_folded: true,
                    ..budget.forms[blade]
                },
            );
        }
        budget.add_steps(0.3);
        budget.forms
    }

    fn buy(&mut self, blade: usize, form: Form) -> bool {
        // The end of a ribbon of more steps can be another one.
        let is_pointed = self.blades[blade].ribbon(form.steps).is_pointed;
        let form = Form { is_pointed, ..form };
        let more = form
            .triangles()
            .saturating_sub(self.forms[blade].triangles());
        if more > self.left {
            return false;
        }
        self.left -= more;
        self.forms[blade] = form;
        true
    }

    /// One step more for the blade that gains most, as long as one is off by more than `least` cells.
    fn add_steps(&mut self, least: f64) {
        loop {
            let gain = |blade: usize| {
                let (steps, measured) = (self.forms[blade].steps, &self.blades[blade]);
                if steps == MOST_STEPS || measured.error(steps) < least {
                    return 0.0;
                }
                measured.error(steps) - measured.error(steps + 1)
            };
            let mut order: Vec<(usize, f64)> = (0..self.forms.len())
                .map(|blade| (blade, gain(blade)))
                .collect();
            order.retain(|(_, gain)| *gain > 0.05);
            order.sort_by(|one, other| other.1.total_cmp(&one.1).then(one.0.cmp(&other.0)));
            let bought = order.iter().any(|(blade, _)| {
                let form = self.forms[*blade];
                self.buy(
                    *blade,
                    Form {
                        steps: form.steps + 1,
                        ..form
                    },
                )
            });
            if !bought {
                return;
            }
        }
    }
}

/// Which cells are behind a ribbon.
fn behind(mask: &Mask, ribbon: &Ribbon) -> Vec<bool> {
    let mut covered = vec![false; mask.cells.len()];
    for two in ribbon.rungs.windows(2) {
        let (low, high) = (two[0], two[1]);
        mark(mask, &mut covered, [low.left, low.right, high.right]);
        mark(mask, &mut covered, [low.left, high.right, high.left]);
    }
    covered
}

/// Measures the blades, and puts those in order that show much of others.
///
/// Where many blades cross, some of what belongs to one is far from it. A ribbon around all of that shows pieces of the others
/// a second time, cut off at its edge. When the others cover it anyway, the ribbon becomes narrow, or goes when it is small.
fn measure(mask: &Mask, web: &Web, blades: &mut Vec<Blade>) -> Vec<Measured> {
    // The narrowest ribbon counts, because the others may become narrower than they are with few steps.
    let cells = |blade: &Measured| behind(mask, &blade.ribbon(MOST_STEPS));
    let mut measured: Vec<Option<Measured>> = blades
        .iter()
        .map(|blade| Some(Measured::of(mask, web, blade)))
        .collect();
    let mut shown: Vec<Vec<bool>> = measured.iter().flatten().map(cells).collect();
    // How many ribbons are in front of each cell.
    let mut times_shown = vec![0_usize; mask.cells.len()];
    for shown in &shown {
        for (times, is_shown) in times_shown.iter_mut().zip(shown) {
            *times += usize::from(*is_shown);
        }
    }
    let filled = mask.filled().count();
    let mut order: Vec<usize> = (0..blades.len()).collect();
    order.sort_by_key(|blade| (blades[*blade].cells.len(), *blade));
    for blade in order {
        let own = blades[blade].cells.len();
        let own_shown = &shown[blade];
        let (mut all, mut alone) = (0, 0);
        for cell in mask.filled().filter(|cell| own_shown[*cell]) {
            all += 1;
            alone += usize::from(times_shown[cell] == 1);
        }
        let is_stem = blades.iter().any(|other| other.on == Some(blade));
        let (becomes, cells) = if own * 40 < filled && !is_stem && alone * 10 < own {
            (None, vec![false; mask.cells.len()])
        } else if own * 5 < all * 3
            && let Some(wide) = &measured[blade]
        {
            let narrow = wide.within(wide.width * 0.7);
            let cells = cells(&narrow);
            let is_lost =
                |cell: &usize| own_shown[*cell] && !cells[*cell] && times_shown[*cell] == 1;
            if mask.filled().filter(is_lost).count() * 200 >= filled {
                continue;
            }
            (Some(narrow), cells)
        } else {
            continue;
        };
        for (cell, times) in times_shown.iter_mut().enumerate() {
            *times = *times + usize::from(cells[cell]) - usize::from(own_shown[cell]);
        }
        shown[blade] = cells;
        measured[blade] = becomes;
    }
    let before = |blade: usize| measured[..blade].iter().flatten().count();
    let numbers: Vec<usize> = (0..blades.len()).map(before).collect();
    let mut left = measured.iter().map(Option::is_some);
    blades.retain(|_| left.next().unwrap_or(true));
    for blade in blades {
        blade.on = blade.on.map(|on| numbers[on]);
    }
    measured.into_iter().flatten().collect()
}

/// How many filled cells are behind a ribbon or a small card.
fn covered(mask: &Mask, ribbons: &[Ribbon], loose: &[Loose]) -> f64 {
    let ribbons: Vec<Vec<bool>> = ribbons.iter().map(|ribbon| behind(mask, ribbon)).collect();
    let is_loose = |cell: usize| {
        let [x, y] = mask.middle(cell);
        loose.iter().any(|card| {
            (card.from[0]..card.to[0]).contains(&x) && (card.from[1]..card.to[1]).contains(&y)
        })
    };
    number(
        mask.filled()
            .filter(|cell| ribbons.iter().any(|ribbon| ribbon[*cell]) || is_loose(*cell))
            .count(),
    )
}

/// How a blade stands in the depth. Lengths are in cells.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lean {
    /// How far in front its root is, and its end.
    root: f64,
    end: f64,
    /// Which share of the lean is the same at every height. The rest comes more and more to the end.
    straight: f64,
    /// How far the right edge is in front of the middle, for each cell to the right: at the root and at the end.
    turn: [f64; 2],
    /// How far the fold is in front, for each cell of half its width.
    fold: f64,
    own: f64,
}

impl Lean {
    fn at(&self, share: f64) -> f64 {
        let bent = share * (self.straight + (1.0 - self.straight) * share);
        self.root + (self.end - self.root) * bent
    }
}

struct Depth {
    leans: Vec<Lean>,
    seed: u64,
}

impl Depth {
    /// Puts the roots into the circle that the roots of the picture are the front of, and the ends into that of the ends.
    fn of(blades: &[Blade], height: f64, seed: u64) -> Self {
        let line = |blade: &Blade| (blade.line[0][0], blade.line[blade.line.len() - 1][0]);
        let ends: Vec<(f64, f64)> = blades.iter().map(line).collect();
        let circle = |sides: Vec<f64>, least: f64| {
            let low = sides.iter().copied().fold(f64::INFINITY, f64::min);
            let high = sides.iter().copied().fold(0.0, f64::max);
            (f64::midpoint(low, high), ((high - low) / 2.0).max(least))
        };
        let roots = circle(ends.iter().map(|ends| ends.0).collect(), height * 0.04);
        let tips = circle(ends.iter().map(|ends| ends.1).collect(), height * 0.2);
        // How far the circle goes to the front at this side. No blade is quite flat, not even the outer ones.
        let front = |(middle, half): (f64, f64), side: f64| {
            let off = side - middle;
            (half * half - off * off).max(half * half * 0.12).sqrt()
        };
        // Neighbours in the picture get places far from each other in the depth.
        let mut order: Vec<usize> = (0..blades.len()).collect();
        order.sort_by(|one, other| ends[*one].1.total_cmp(&ends[*other].1).then(one.cmp(other)));
        let mut places = vec![0.0; blades.len()];
        for (place, blade) in order.into_iter().enumerate() {
            places[blade] = spread(seed, place);
        }
        // A branch begins where its stem is, so the stems come first.
        let mut first: Vec<usize> = (0..blades.len()).collect();
        first.sort_by_key(|blade| (blades[*blade].on.is_some(), blades[*blade].first, *blade));
        let mut leans: Vec<Option<Lean>> = vec![None; blades.len()];
        for blade in first {
            let mut chance = Chance::new(seed, blade as u64);
            let (root, end) = ends[blade];
            let place = places[blade];
            // The roots stand anywhere in their circle, and the ends are near the edge of theirs, as grass falls apart.
            let out = place.signum() * (0.3 + 0.7 * place.abs());
            let stem = blades[blade].on.and_then(|on| {
                let stem = leans[on]?;
                let steps = f64::from(blades[blade].first.saturating_sub(blades[on].first));
                Some(stem.at((steps / number(blades[on].line.len())).min(1.0)))
            });
            let own_root = front(roots, root) * (0.9 * place + chance.between(-0.1, 0.1));
            let root = stem.unwrap_or(own_root);
            // A wide piece stays nearer to the middle, and is turned less, so that it does not leave the circle.
            let wide = blades[blade].width;
            let end = front(tips, end) * out * (1.0 - (wide / (2.0 * tips.1)).min(0.5));
            // A short blade does not lie down.
            let line = &blades[blade].line;
            let long = length(minus(line[line.len() - 1], line[0]));
            let end = root + (end - root).clamp(-0.7 * long, 0.7 * long);
            let most = (tips.1 / wide.max(1.0)).min(1.0);
            let side = chance.side();
            let turn = side * most * chance.between(0.55, 1.15);
            leans[blade] = Some(Lean {
                root,
                end,
                straight: chance.between(0.15, 0.55),
                turn: [turn, turn * chance.between(0.3, 1.0) + 0.25 * chance.side()],
                fold: chance.between(0.35, 0.6) * (end - root).signum(),
                own: chance.share(),
            });
        }
        Self {
            leans: leans.into_iter().flatten().collect(),
            seed,
        }
    }

    /// How far in front the blade is that is nearest to a loose piece.
    fn near(&self, blades: &[Blade], at: Flat) -> f64 {
        let mut best = (0.0, f64::INFINITY);
        for (blade, lean) in blades.iter().zip(&self.leans) {
            for (step, point) in blade.line.iter().enumerate() {
                let away = length(minus(*point, at));
                if away < best.1 {
                    best = (lean.at(number(step) / number(blade.line.len())), away);
                }
            }
        }
        best.0
    }
}

struct Maker<'a> {
    mask: &'a Mask,
    shape: Shape,
    /// The lower edge of the plant.
    lowest: f64,
}

impl Maker<'_> {
    /// Keeps a point on the card, so that no corner has a place outside of the picture.
    fn inside(&self, [x, y]: Flat) -> Flat {
        [
            x.clamp(0.0, f64::from(self.mask.wide)),
            y.clamp(0.0, f64::from(self.mask.high)),
        ]
    }

    fn solid(&self, at: Flat, front: f64) -> Solid {
        let [x, y] = self.mask.on_card(at);
        [x, y, front * self.mask.unit]
    }

    fn blade(&mut self, ribbon: &Ribbon, is_folded: bool, lean: &Lean) {
        let last = ribbon.rungs.len() - 1;
        // Left, middle and right of each rung.
        let rungs: Vec<([Flat; 3], [Solid; 3])> = ribbon
            .rungs
            .iter()
            .map(|rung| {
                let (left, right) = (self.inside(rung.left), self.inside(rung.right));
                let flat = [left, mix(left, right, 0.5), right];
                let half = length(minus(right, left)) / 2.0;
                let front = lean.at(rung.share);
                let turn = lean.turn[0] + (lean.turn[1] - lean.turn[0]) * rung.share;
                let fold = if is_folded { lean.fold * half } else { 0.0 };
                let fronts = [front - turn * half, front + fold, front + turn * half];
                (
                    flat,
                    std::array::from_fn(|at| self.solid(flat[at], fronts[at])),
                )
            })
            .collect();
        let mut before: Option<[u32; 3]> = None;
        for (number, (rung, (flat, places))) in ribbon.rungs.iter().zip(&rungs).enumerate() {
            let is_point = ribbon.is_pointed && number == last;
            let (low, high) = (number.saturating_sub(1), (number + 1).min(last));
            let up = minus(rungs[high].1[1], rungs[low].1[1]);
            // At a point the blade is as wide as nothing, so it looks where it looked before.
            let wide = if is_point { rungs[low].1 } else { *places };
            let across = |from: usize, to: usize| minus(wide[to], wide[from]);
            let normal =
                |across: Solid| facing(unit(cross(across, up), [0.0, 0.0, 1.0]), [0.0, 0.0, 1.0]);
            let sides = if is_folded {
                let [left, right] = [normal(across(0, 1)), normal(across(1, 2))];
                [left, unit(plus(left, right), left), right]
            } else {
                // A blade without a fold takes the light as if it were round.
                let middle = normal(across(0, 2));
                let out = times(unit(across(0, 2), [1.0, 0.0, 0.0]), 0.45);
                [
                    unit(minus(middle, out), middle),
                    middle,
                    unit(plus(middle, out), middle),
                ]
            };
            let corner = |at: usize| Corner {
                place: places[at].map(short),
                normal: sides[at].map(short),
                picture: self.mask.in_picture(flat[at]),
                tint: [1.0; 3],
                from_root: short(rung.far * self.mask.unit),
                loose: short(rung.share * rung.share),
                own: short(lean.own),
            };
            if is_point {
                let tip = corner(1);
                let tip = self.shape.add(tip);
                if let Some([left, middle, right]) = before {
                    if is_folded {
                        self.shape.triangles.push([left, middle, tip]);
                        self.shape.triangles.push([middle, right, tip]);
                    } else {
                        self.shape.triangles.push([left, right, tip]);
                    }
                }
                continue;
            }
            let corners = [corner(0), corner(1), corner(2)];
            let left = self.shape.add(corners[0]);
            let middle = if is_folded {
                self.shape.add(corners[1])
            } else {
                left
            };
            let right = self.shape.add(corners[2]);
            if let Some([low_left, low_middle, low_right]) = before {
                if is_folded {
                    self.shape.add_four([low_left, low_middle, left, middle]);
                    self.shape.add_four([low_middle, low_right, middle, right]);
                } else {
                    self.shape.add_four([low_left, low_right, left, right]);
                }
            }
            before = Some([left, middle, right]);
        }
    }

    fn loose(&mut self, card: Loose, front: f64, mut chance: Chance) {
        let ([left, top], [right, bottom]) = (card.from, card.to);
        let half = minus(card.to, card.from);
        // It is turned to a side and leans back or forth, like a flower that looks somewhere.
        let turn = chance.side() * chance.between(0.4, 0.9) * half[0] / 2.0;
        let tip = chance.between(-0.6, 0.6) * half[1] / 2.0;
        let own = short(chance.share());
        let flat = [[left, bottom], [right, bottom], [left, top], [right, top]];
        let fronts = [
            front - turn - tip,
            front + turn - tip,
            front - turn + tip,
            front + turn + tip,
        ];
        let places: [Solid; 4] = std::array::from_fn(|at| self.solid(flat[at], fronts[at]));
        let normal = cross(minus(places[1], places[0]), minus(places[2], places[0]));
        let normal = unit(normal, [0.0, 0.0, 1.0]).map(short);
        let numbers = std::array::from_fn(|at| {
            let corner = Corner {
                place: places[at].map(short),
                normal,
                picture: self.mask.in_picture(flat[at]),
                tint: [1.0; 3],
                from_root: short((self.lowest - flat[at][1]) * self.mask.unit),
                loose: 1.0,
                own,
            };
            self.shape.add(corner)
        });
        self.shape.add_four(numbers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::look::{View, compare, width};
    use crate::tests::made::{self, Sheet};
    use crate::tests::{check, print, turned_right};

    const SIZE: [f32; 2] = [0.6, 0.6];

    fn plants() -> Vec<Sheet> {
        let mut plants = vec![made::flowers(256, 5, 2), made::flowers(256, 12, 7)];
        for seed in 1..5 {
            plants.push(made::tuft(256, 4 + 2 * u32::try_from(seed).unwrap(), seed));
            plants.push(made::thick_tuft(256, 10, seed));
            plants.push(made::thick_tuft(256, 30, seed));
        }
        plants
    }

    #[test]
    fn a_tuft_keeps_its_blades_and_its_outline_from_the_front() {
        for (count, seed) in [(3, 1), (7, 2), (9, 3), (12, 4)] {
            let sheet = made::tuft(512, count, seed);
            let made = tuft(&sheet.picture(), SIZE).unwrap();
            assert_eq!(number(made.blades), f64::from(count));
            let [covered, beside] = compare(&[(&made.shape, &sheet)], &sheet, SIZE, 0);
            assert!(covered > 0.98, "{count} blades: {covered}");
            // Every corner is where the picture has it, so nothing can be beside it but a pixel at an edge.
            assert!(beside < 0.02, "{count} blades: {beside}");
        }
    }

    #[test]
    fn whatever_the_picture_holds_the_limits_stay_and_the_outline_too() {
        for (at, sheet) in plants().iter().enumerate() {
            let made = tuft(&sheet.picture(), SIZE).unwrap_or_else(|why| panic!("{at}: {why}"));
            assert!(made.shape.triangles.len() <= MOST_TRIANGLES, "{at}");
            check(&made.shape);
            assert!(
                turned_right(&made.shape) > 0.9,
                "{at}: {}",
                turned_right(&made.shape)
            );
            let [covered, beside] = compare(&[(&made.shape, sheet)], sheet, SIZE, 0);
            assert!(covered > 0.95 && beside < 0.05, "{at}: {covered} {beside}");
            assert!((f64::from(made.covered) - covered).abs() < 0.04, "{at}");
        }
    }

    #[test]
    fn a_tuft_has_blades_to_all_sides() {
        for (at, sheet) in plants().iter().enumerate() {
            let shape = tuft(&sheet.picture(), SIZE).unwrap().shape;
            let [front, side] =
                [View::Front, View::Side].map(|view| width(&[(&shape, sheet)], view, SIZE));
            assert!(
                side > front * 0.3 && side < front * 1.3,
                "{at}: {side} of {front}"
            );
            // The upper ends are in front of the card and behind it, and not all of the same height there.
            let high = shape.corners.iter().filter(|corner| corner.loose >= 1.0);
            let (before, behind) =
                high.partition::<Vec<&Corner>, _>(|corner| corner.place[2] > 0.0);
            assert!(
                before.len() > 1 && behind.len() > 1,
                "{at}: {before:?} {behind:?}"
            );
        }
    }

    #[test]
    fn a_corner_says_what_the_wind_and_the_light_need() {
        let sheet = made::tuft(256, 6, 2);
        let shape = tuft(&sheet.picture(), SIZE).unwrap().shape;
        let of = |own: f32| {
            shape
                .corners
                .iter()
                .filter(move |corner| corner.own.to_bits() == own.to_bits())
        };
        let mut blades: Vec<u32> = shape
            .corners
            .iter()
            .map(|corner| corner.own.to_bits())
            .collect();
        blades.dedup();
        assert_eq!(blades.len(), 6);
        for blade in blades {
            let corners: Vec<&Corner> = of(f32::from_bits(blade)).collect();
            assert!(corners.is_sorted_by(|low, high| low.from_root <= high.from_root));
            assert!(corners.is_sorted_by(|low, high| low.loose <= high.loose));
            let (foot, tip) = (corners[0], corners[corners.len() - 1]);
            assert_eq!([foot.from_root, foot.loose, foot.place[1]], [0.0; 3]);
            assert!(tip.from_root >= tip.place[1] * 0.95 && tip.loose > 0.99);
            // The two sides of a rung look to different sides.
            let (left, right) = (
                corners[0],
                corners[1..].iter().find(|other| other.from_root > 0.0),
            );
            let across: f32 = (0..3)
                .map(|side| left.normal[side] * right.unwrap().normal[side])
                .sum();
            assert!(across < 1.0 - 1e-4 || corners.len() < 5);
        }
        for corner in &shape.corners {
            // The place in the picture is that on the card.
            assert!((corner.picture[0] - (corner.place[0] / SIZE[0] + 0.5)).abs() < 1e-5);
            assert!((corner.picture[1] - (1.0 - corner.place[1] / SIZE[1])).abs() < 1e-5);
            assert_eq!(
                corner.tint.map(f32::to_bits),
                [1.0_f32; 3].map(f32::to_bits)
            );
        }
    }

    #[test]
    fn a_part_of_a_picture_makes_the_plant_that_is_in_it() {
        let alone = made::tuft(256, 6, 2);
        let mut both = Sheet::empty(512, 256);
        for (row, pixels) in alone.rgba.chunks(256 * 4).enumerate() {
            both.rgba[row * 512 * 4..][256 * 4..512 * 4].copy_from_slice(pixels);
        }
        let one = tuft(&alone.picture(), SIZE).unwrap().shape;
        let other = tuft(&both.picture().part([0.5, 0.0, 1.0, 1.0]), SIZE)
            .unwrap()
            .shape;
        assert_eq!(one.triangles, other.triangles);
        for (one, other) in one.corners.iter().zip(&other.corners) {
            assert_eq!(one.place.map(f32::to_bits), other.place.map(f32::to_bits));
            assert!((other.picture[0] - (0.5 + one.picture[0] / 2.0)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_picture_that_does_not_fit_keeps_its_cards_and_says_why() {
        let why = |sheet: &Sheet| tuft(&sheet.picture(), SIZE).unwrap_err();
        assert_eq!(
            why(&Sheet::from(64, 64, |_, _| true)),
            Reason::NothingSeeThrough
        );
        assert_eq!(why(&Sheet::empty(64, 64)), Reason::NothingToSee);
        // A sign, a hedge with a rough upper edge, and a ball.
        let sign = Sheet::from(256, 256, |x, y| (40..200).contains(&x) && y > 100);
        let hedge = Sheet::from(256, 256, |x, y| {
            x > 20 && x < 230 && y > 100 + (x / 4 * 7) % 12
        });
        let ball = Sheet::from(256, 256, |x, y| {
            x.abs_diff(128).pow(2) + y.abs_diff(150).pow(2) < 9_000
        });
        for sheet in [&sign, &hedge, &ball] {
            assert_eq!(why(sheet), Reason::OneBlock);
        }
        let comb = Sheet::from(512, 512, |x, _| x % 10 < 5);
        assert_eq!(why(&comb), Reason::TooManyBlades);
        let dots = Sheet::from(512, 512, |x, y| y > 500 || (x % 40 < 20 && y % 40 < 20));
        assert_eq!(why(&dots), Reason::TooManyBlades);
        assert_eq!(why(&made::maze(256)), Reason::TooManyBlades);
        let short = Sheet {
            rgba: Vec::new(),
            ..Sheet::empty(8, 8)
        };
        assert_eq!(why(&short), Reason::BrokenPicture);
        assert_eq!(
            tuft(&comb.picture(), [0.0, 1.0]).unwrap_err(),
            Reason::BrokenSize
        );
    }

    #[test]
    fn a_ribbon_does_not_show_much_of_other_blades() {
        // Here one blade in the middle of many had a piece of all of them around its end.
        for (blades, seed) in [(30, 2), (30, 4), (40, 21)] {
            let sheet = made::thick_tuft(256, blades, seed);
            let made = tuft(&sheet.picture(), SIZE).unwrap();
            let width = |rung: &[Corner]| {
                let way = |side: usize| rung[0].place[side] - rung[rung.len() - 1].place[side];
                (way(0) * way(0) + way(1) * way(1)).sqrt()
            };
            let rungs = made.shape.corners.chunk_by(|one, other| {
                one.own.to_bits() == other.own.to_bits()
                    && one.from_root.to_bits() == other.from_root.to_bits()
            });
            let widest = rungs.map(width).fold(0.0, f32::max);
            assert!(widest < SIZE[0] * 0.4, "{blades} {seed}: {widest}");
        }
    }

    #[test]
    fn a_blade_that_winds_too_much_keeps_the_card() {
        let ways = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
        let point = |quarter: usize| {
            let far = 125.0 - 7.0 * number(quarter);
            plus([128.0; 2], times(ways[quarter % 4], far))
        };
        // One line that goes inwards, and no ribbon of five steps does that. The longer one is not even tried.
        for quarters in [6, 14] {
            let mut spiral = Sheet::empty(256, 256);
            for quarter in 0..quarters {
                let (from, to) = (point(quarter), point(quarter + 1));
                let over = minus(plus(from, to), [128.0; 2]);
                spiral.stroke([from, over, to], |_| 4.0, [0.5; 3]);
            }
            assert_eq!(
                tuft(&spiral.picture(), SIZE).unwrap_err(),
                Reason::OutlineLost,
                "{quarters}"
            );
        }
    }

    #[test]
    fn a_blade_that_hides_behind_others_leaves_its_triangles_to_them() {
        let sheet = made::thick_tuft(512, 30, 5);
        let mask = Mask::of(&sheet.picture(), [0.9, 0.6], FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        let wanted = Wanted {
            height: 300.0,
            most: MOST_FOUND,
            is_grass: true,
        };
        let mut blades = bundle(
            &mask,
            find(&mask, &web, |_| true, wanted).blades,
            MOST_BLADES,
        );
        let hidden = Blade {
            cells: blades[0].cells[..40].to_vec(),
            on: Some(0),
            ..blades[0].clone()
        };
        blades.insert(1, hidden);
        let before = blades.len();
        let measured = measure(&mask, &web, &mut blades);
        assert!(blades.len() < before && measured.len() == blades.len());
        assert!(blades.iter().all(|blade| blade.cells.len() > 40));
        let count = blades.len();
        assert!(
            blades
                .iter()
                .all(|blade| blade.on.is_none_or(|on| on < count))
        );
    }

    #[test]
    fn many_loose_pieces_share_a_few_cards() {
        let sheet = made::flowers(512, 14, 3);
        let made = tuft(&sheet.picture(), SIZE).unwrap();
        let loose = made
            .shape
            .corners
            .iter()
            .filter(|corner| corner.loose >= 1.0);
        assert!(loose.count() >= MOST_LOOSE * 4);
        assert!(made.shape.triangles.len() <= MOST_TRIANGLES);
        let two = |from: f64, to: f64| Loose {
            from: [from; 2],
            to: [to; 2],
        };
        assert_eq!(two(0.0, 1.0).with(&two(3.0, 4.0)), two(0.0, 4.0));
        assert_eq!(two(0.0, 2.0).middle(), [1.0; 2]);
    }

    #[test]
    fn a_loose_card_takes_the_depth_of_the_nearest_blade() {
        let blade = |x| Blade {
            first: 0,
            line: vec![[x, 0.0], [x + 1.0, 0.0]],
            cells: Vec::new(),
            on: None,
            width: 1.0,
        };
        let lean = |depth| Lean {
            root: depth,
            end: depth,
            straight: 0.5,
            turn: [0.0; 2],
            fold: 0.0,
            own: 0.0,
        };
        let blades = [blade(0.0), blade(10.0)];
        let depth = Depth {
            leans: vec![lean(2.0), lean(8.0)],
            seed: 0,
        };
        assert_eq!(depth.near(&blades, [1.0, 0.0]), 2.0);
        assert_eq!(depth.near(&blades, [9.0, 0.0]), 8.0);
    }

    #[test]
    fn a_loose_card_is_turned_and_tipped_in_proportion_to_its_size() {
        let sheet = made::flowers(256, 5, 2);
        let mask = Mask::of(&sheet.picture(), SIZE, FINEST).unwrap();
        let card = |wide: f64, high: f64| Loose {
            from: [20.0, 40.0],
            to: [20.0 + wide, 40.0 + high],
        };
        // The depth of each of the four corners, in cells, so that only the size of the card changes.
        let fronts = |card: Loose| {
            let mut maker = Maker {
                mask: &mask,
                shape: Shape::default(),
                lowest: 0.0,
            };
            maker.loose(card, 30.0, Chance::new(7, 1000));
            let mut depths = [0.0; 4];
            for (at, corner) in maker.shape.corners.iter().enumerate() {
                depths[at] = f64::from(corner.place[2]) / mask.unit;
            }
            depths
        };
        let close = |one: f64, other: f64| (one - other).abs() < 1e-3;
        let one = fronts(card(6.0, 4.0));
        // The corners lean around the front of the nearest blade, two by two.
        assert!(close(one[0] + one[3], one[1] + one[2]), "{one:?}");
        assert!(close(one[0] + one[3], 60.0), "{one:?}");
        // The turn grows with the width of the card, and the tip with its height.
        let wide = fronts(card(12.0, 4.0));
        let high = fronts(card(6.0, 8.0));
        assert!(
            close(wide[1] - wide[0], 2.0 * (one[1] - one[0])),
            "{one:?} {wide:?}"
        );
        assert!(
            close(high[2] - high[0], 2.0 * (one[2] - one[0])),
            "{one:?} {high:?}"
        );
    }

    #[test]
    fn only_a_piece_shorter_than_a_quarter_of_the_plant_is_loose() {
        // One blade reaches the ground and two pieces float above it. The plant is 161 rows high, so
        // a quarter of it is 40.25 rows: the piece of 41 rows is a blade, the one of 40 rows is loose.
        let sheet = Sheet::from(256, 256, |x, y| {
            let blade = (20..24).contains(&x) && (40..201).contains(&y);
            let tall = (100..108).contains(&x) && (100..141).contains(&y);
            let short = (140..148).contains(&x) && (145..185).contains(&y);
            blade || tall || short
        });
        let mask = Mask::of(&sheet.picture(), SIZE, FINEST).unwrap();
        let [lowest, highest] = rows(&mask);
        assert_eq!(lowest - highest + 1, 161);
        let pieces = mask.pieces(true);
        let floating = |column| {
            pieces
                .all
                .iter()
                .find(|piece| piece.from[0] == column)
                .unwrap()
        };
        let tall_piece = floating(100);
        let short_piece = floating(140);
        assert_eq!(tall_piece.to[1] - tall_piece.from[1] + 1, 41);
        assert_eq!(short_piece.to[1] - short_piece.from[1] + 1, 40);
        assert!(tall_piece.to[1] < ground(&mask));
        assert!(short_piece.to[1] < ground(&mask));
        let made = tuft(&sheet.picture(), SIZE).unwrap();
        assert_eq!(made.blades, 2);
    }

    #[test]
    fn a_step_goes_to_the_blade_whose_error_falls_most() {
        let sheet = made::flowers(256, 5, 2);
        let mask = Mask::of(&sheet.picture(), SIZE, FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        let wanted = Wanted {
            height: 300.0,
            most: MOST_FOUND,
            is_grass: true,
        };
        let mut blades = bundle(
            &mask,
            find(&mask, &web, |_| true, wanted).blades,
            MOST_BLADES,
        );
        let measured = measure(&mask, &web, &mut blades);
        let forms = measured
            .iter()
            .map(|_| Form {
                steps: FEWEST_STEPS,
                is_folded: false,
                is_pointed: true,
            })
            .collect();
        let gains: Vec<_> = measured
            .iter()
            .enumerate()
            .map(|(at, blade)| {
                (
                    at,
                    blade.error(FEWEST_STEPS) - blade.error(FEWEST_STEPS + 1),
                )
            })
            .collect();
        let expected = gains
            .iter()
            .filter(|gain| gain.1 > 0.05)
            .max_by(|one, other| one.1.total_cmp(&other.1).then(other.0.cmp(&one.0)))
            .map(|gain| gain.0);
        assert!(expected.is_some());
        // A pointed form needs two or three triangles for one more step, so this budget makes one choice.
        let mut budget = Budget {
            blades: &measured,
            forms,
            left: 3,
        };
        budget.add_steps(0.0);
        let actual = budget
            .forms
            .iter()
            .position(|form| form.steps != FEWEST_STEPS);
        assert_eq!(actual, expected, "gains={gains:?}");
    }

    #[test]
    fn the_same_picture_gives_the_same_shape_on_every_machine() {
        let sheet = made::thick_tuft(256, 16, 11);
        let made = tuft(&sheet.picture(), SIZE).unwrap();
        assert_eq!(made, tuft(&sheet.picture(), SIZE).unwrap());
        assert_eq!(print(&made.shape), 5_070_617_351_901_270_917);
    }
}
