// SPDX-License-Identifier: GPL-3.0-only
//! A blade of the picture as a ribbon of a few steps that covers all of its cells.

use crate::blades::Blade;
use crate::mask::{BESIDE, Mask};
use crate::vector::{Flat, dot, length, minus, mix, number, plus, right_of, times, unit, whole};
use crate::web::Web;

/// The fewest and the most steps of a ribbon.
pub const FEWEST_STEPS: usize = 3;
/// See [`FEWEST_STEPS`].
pub const MOST_STEPS: usize = 5;
/// A blade is measured at so many places at least and at most.
const PLACES: [usize; 2] = [8, 48];

/// The two edges of a ribbon at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rung {
    pub left: Flat,
    pub right: Flat,
    /// The way from the ground to here, in cells.
    pub far: f64,
    /// The share of the blade that is below.
    pub share: f64,
}

/// One place of a stem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub middle: Flat,
    /// To the right of the way up, 1 long.
    pub across: Flat,
    /// Half as wide as the stem is.
    pub half: f64,
    /// The way from the ground to here, in cells.
    pub far: f64,
    /// The share of the stem that is below.
    pub share: f64,
}

/// A ribbon in the plane of the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Ribbon {
    /// The places from the root up, one more than steps. When it ends in a point, both edges of the last are the same.
    pub rungs: Vec<Rung>,
    /// Whether it ends in a point.
    pub is_pointed: bool,
}

/// A blade measured along its length, from which ribbons of more or fewer steps can be made.
#[derive(Debug, Clone)]
pub struct Measured {
    places: Vec<Place>,
    /// For 3, 4 and 5 steps: the places at which they begin and end, and how far the edges are from the blade there, in cells.
    choices: Vec<(Vec<usize>, f64)>,
    pub width: f64,
    /// Whether it stands on the ground.
    is_foot: bool,
}

#[derive(Debug, Clone, Copy)]
struct Place {
    middle: Flat,
    /// To the right of the way up.
    across: Flat,
    /// How far the blade goes to the left and to the right of its middle.
    left: f64,
    right: f64,
    far: f64,
    share: f64,
}

impl Place {
    fn edge(&self, is_right: bool) -> Flat {
        let out = if is_right { self.right } else { -self.left };
        plus(self.middle, times(self.across, out))
    }
}

/// The line of a blade with an end at both sides: each point is at the middle of its step, but the first and the last.
fn at(blade: &Blade, step: f64, along: f64) -> Flat {
    let line = &blade.line;
    let last = line.len() - 1;
    let end = |from: Flat, before: Flat, up: f64| {
        let way = if last == 0 {
            [0.0, -step * up]
        } else {
            minus(from, before)
        };
        plus(from, times(way, 0.5))
    };
    if along <= 0.5 {
        let foot = end(line[0], line[1.min(last)], -1.0);
        mix(foot, line[0], (along * 2.0).max(0.0))
    } else if along >= number(last) + 0.5 {
        let tip = end(line[last], line[last.saturating_sub(1)], 1.0);
        mix(
            line[last],
            tip,
            ((along - number(last) - 0.5) * 2.0).min(1.0),
        )
    } else {
        let before = whole(along - 0.5).unsigned_abs() as usize;
        mix(line[before], line[before + 1], along - 0.5 - number(before))
    }
}

impl Measured {
    pub fn of(mask: &Mask, web: &Web, blade: &Blade) -> Self {
        let long = number(blade.line.len());
        let count = blade.line.len().clamp(PLACES[0], PLACES[1]);
        let line = |place: usize| at(blade, web.step, long * number(place) / number(count));
        let mut places: Vec<Place> = (0..=count)
            .map(|place| {
                let way = minus(line((place + 1).min(count)), line(place.saturating_sub(1)));
                Place {
                    middle: line(place),
                    across: right_of(unit(way, [0.0, -1.0])),
                    left: 0.0,
                    right: 0.0,
                    far: (f64::from(blade.first) + long * number(place) / number(count)) * web.step,
                    share: number(place) / number(count),
                }
            })
            .collect();
        let mut foot: Option<[f64; 3]> = None;
        for cell in &blade.cells {
            let steps = f64::from(web.far[*cell]) / (f64::from(BESIDE) * web.step);
            let along = (steps - f64::from(blade.first)).clamp(0.0, long) / long * number(count);
            let point = mask.middle(*cell);
            let place = &mut places[(whole(along + 0.5).unsigned_abs() as usize).min(count)];
            let out = dot(minus(point, place.middle), place.across);
            place.left = place.left.max(0.5 - out);
            place.right = place.right.max(0.5 + out);
            if along < 1.0 {
                let [left, right, low] = foot.unwrap_or([f64::MAX, 0.0, 0.0]);
                foot = Some([
                    left.min(point[0] - 0.5),
                    right.max(point[0] + 0.5),
                    low.max(point[1] + 0.5),
                ]);
            }
        }
        if let (None, Some([left, right, low])) = (blade.on, foot) {
            // It stands on the ground, which is level.
            let half = (right - left) / 2.0;
            places[0] = Place {
                middle: [f64::midpoint(left, right), low],
                across: [1.0, 0.0],
                left: half,
                right: half,
                ..places[0]
            };
        } else {
            // It comes out of a stem, of which few cells are its own.
            let least = blade.width * 0.35;
            places[0].left = places[0].left.max(least);
            places[0].right = places[0].right.max(least);
        }
        let choices = choices(&places);
        Self {
            places,
            choices,
            width: blade.width,
            is_foot: blade.on.is_none(),
        }
    }

    /// The same blade when no edge is farther from its middle than this.
    pub fn within(&self, half: f64) -> Self {
        let mut places = self.places.clone();
        for place in &mut places {
            place.left = place.left.clamp(-half, half);
            place.right = place.right.clamp(-half, half);
        }
        Self {
            choices: choices(&places),
            places,
            ..*self
        }
    }

    /// How far the edges of a ribbon of so many steps are from those of the blade, in cells.
    pub fn error(&self, steps: usize) -> f64 {
        self.choices[steps - FEWEST_STEPS].1
    }

    /// The ribbon of so many steps.
    pub fn ribbon(&self, steps: usize) -> Ribbon {
        let chosen = &self.choices[steps - FEWEST_STEPS].0;
        let mut rungs: Vec<Place> = chosen.iter().map(|place| self.places[*place]).collect();
        let last = rungs.len() - 1;
        let (before, end) = (rungs[last - 1], rungs[last]);
        let [wide, narrow] = [before, end].map(|place| place.left + place.right);
        let is_pointed = narrow < wide * 0.6;
        if is_pointed {
            let way = minus(end.middle, before.middle);
            // So far on that the end of the blade fits below the point.
            let on = (narrow / (wide - narrow).max(1e-9)).min(1.5 * wide / length(way).max(1e-9));
            let middle = f64::midpoint(end.right, -end.left);
            let middle = plus(end.middle, times(end.across, middle));
            rungs[last] = Place {
                middle: plus(middle, times(way, on)),
                left: 0.0,
                right: 0.0,
                ..end
            };
        }
        // Where a blade turns sharply, an edge would have to go very far out for that. It does not, and a bit is not covered.
        let most: Vec<[f64; 2]> = (0..=last)
            .map(|rung| {
                let (from, to) = (rung.saturating_sub(1), (rung + 1).min(last));
                let near = &self.places[chosen[from]..=chosen[to]];
                [
                    near.iter().map(|place| place.left).fold(0.0, f64::max) * 2.2,
                    near.iter().map(|place| place.right).fold(0.0, f64::max) * 2.2,
                ]
            })
            .collect();
        for _ in 0..3 {
            for step in 0..last {
                let is_point = is_pointed && step + 1 == last;
                self.widen(&mut rungs, step, [chosen[step], chosen[step + 1]], is_point);
            }
            for (rung, [left, right]) in rungs.iter_mut().zip(&most) {
                rung.left = rung.left.min(*left);
                rung.right = rung.right.min(*right);
            }
        }
        let rungs = rungs.into_iter().map(|place| Rung {
            left: place.edge(false),
            right: place.edge(true),
            far: place.far,
            share: place.share,
        });
        Ribbon {
            rungs: rungs.collect(),
            is_pointed,
        }
    }

    /// The blade as a round stem: for so many steps the middle and half the width where they begin and end.
    pub fn stem(&self, steps: usize) -> Vec<Ring> {
        let chosen = &self.choices[steps - FEWEST_STEPS].0;
        let ring = |place: &usize| {
            let place = self.places[*place];
            let off = (place.right - place.left) / 2.0;
            Ring {
                middle: plus(place.middle, times(place.across, off)),
                across: place.across,
                half: f64::midpoint(place.right, place.left),
                far: place.far,
                share: place.share,
            }
        };
        let mut rings: Vec<Ring> = chosen.iter().map(ring).collect();
        // Where another one begins, the cells of both are around it. Only the foot of a trunk may be wider.
        let most = |at: usize| if at == 0 && self.is_foot { 1.8 } else { 1.15 };
        for (at, ring) in rings.iter_mut().enumerate() {
            ring.half = ring.half.min(self.width / 2.0 * most(at));
        }
        rings
    }

    /// Makes a step of a ribbon so wide that the blade between its ends is in it.
    fn widen(&self, rungs: &mut [Place], step: usize, [from, to]: [usize; 2], is_point: bool) {
        let between = self.places[from..to].iter().enumerate().skip(1);
        for (steps, blade) in between {
            let share = number(steps) / number(to - from);
            for is_right in [false, true] {
                let edge = mix(
                    rungs[step].edge(is_right),
                    rungs[step + 1].edge(is_right),
                    share,
                );
                let out = dot(minus(blade.edge(is_right), edge), blade.across);
                let out = if is_right { out } else { -out };
                if out <= 0.0 {
                    continue;
                }
                let (low, high) = if is_point {
                    (out / (1.0 - share).max(0.5), 0.0)
                } else {
                    let whole = (1.0 - share) * (1.0 - share) + share * share;
                    (out * (1.0 - share) / whole, out * share / whole)
                };
                for (rung, more) in [(step, low), (step + 1, high)] {
                    let rung = &mut rungs[rung];
                    if is_right {
                        rung.right += more;
                    } else {
                        rung.left += more;
                    }
                }
            }
        }
    }
}

/// For each number of steps the places where a ribbon should have its rungs, so that its edges are nearest to the blade.
fn choices(places: &[Place]) -> Vec<(Vec<usize>, f64)> {
    let last = places.len() - 1;
    let edges: Vec<[Flat; 2]> = places
        .iter()
        .map(|place| [place.edge(false), place.edge(true)])
        .collect();
    let miss = |from: usize, to: usize| {
        let mut sum = 0.0;
        for place in from + 1..to {
            let share = number(place - from) / number(to - from);
            for side in 0..2 {
                let edge = mix(edges[from][side], edges[to][side], share);
                let off = minus(edges[place][side], edge);
                sum += dot(off, off);
            }
        }
        sum
    };
    let mut misses = vec![0.0; (last + 1) * (last + 1)];
    for from in 0..last {
        for to in from + 1..=last {
            misses[from * (last + 1) + to] = miss(from, to);
        }
    }
    // `best[place]` is the least that the steps so far can miss when they end at this place, and where the last one began.
    let mut best: Vec<f64> = (0..=last).map(|to| misses[to]).collect();
    let mut came: Vec<Vec<usize>> = vec![vec![0; last + 1]];
    let mut choices = Vec::new();
    for steps in 2..=MOST_STEPS {
        let mut next = vec![f64::INFINITY; last + 1];
        let mut from_where = vec![0; last + 1];
        for to in steps..=last {
            for from in steps - 1..to {
                let miss = best[from] + misses[from * (last + 1) + to];
                if miss < next[to] {
                    next[to] = miss;
                    from_where[to] = from;
                }
            }
        }
        best = next;
        came.push(from_where);
        if steps >= FEWEST_STEPS {
            let mut chosen = vec![last];
            for step in (1..steps).rev() {
                chosen.push(came[step][chosen[chosen.len() - 1]]);
            }
            chosen.push(0);
            chosen.reverse();
            choices.push((chosen, (best[last] / number(2 * last)).sqrt()));
        }
    }
    choices
}

/// Marks the cells whose middle is in a triangle.
pub fn mark(mask: &Mask, covered: &mut [bool], triangle: [Flat; 3]) {
    let side = |one: Flat, other: Flat, point: Flat| {
        let (way, to) = (minus(other, one), minus(point, one));
        way[0] * to[1] - way[1] * to[0]
    };
    let [one, two, three] = triangle;
    let turn = side(one, two, three);
    if turn == 0.0 {
        return;
    }
    let range = |axis: usize, end: i32| {
        let sides = triangle.map(|point| point[axis]);
        let low = sides[0].min(sides[1]).min(sides[2]);
        let high = sides[0].max(sides[1]).max(sides[2]);
        whole(low).clamp(0, end)..whole(high + 1.0).clamp(0, end)
    };
    for y in range(1, mask.high) {
        for x in range(0, mask.wide) {
            let point = [f64::from(x) + 0.5, f64::from(y) + 0.5];
            let is_in = |one, other| side(one, other, point) * turn >= -1e-6;
            if is_in(one, two)
                && is_in(two, three)
                && is_in(three, one)
                && let Some(cell) = mask.at(x, y)
            {
                covered[cell] = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blades::{Wanted, find};
    use crate::mask::FINEST;
    use crate::tests::made::Sheet;

    fn blade(line: [Flat; 3], half: impl Fn(f64) -> f64) -> (Mask, Measured) {
        let mut sheet = Sheet::empty(256, 256);
        sheet.stroke(line, half, [0.5; 3]);
        measured(&sheet)
    }

    fn measured(sheet: &Sheet) -> (Mask, Measured) {
        let mask = Mask::of(&sheet.picture(), [1.0, 1.0], FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        let wanted = Wanted {
            height: 250.0,
            most: 4,
            is_grass: true,
        };
        let found = find(&mask, &web, |_| true, wanted).blades;
        assert_eq!(found.len(), 1);
        let measured = Measured::of(&mask, &web, &found[0]);
        (mask, measured)
    }

    fn covered(mask: &Mask, ribbon: &Ribbon) -> f64 {
        let mut covered = vec![false; mask.cells.len()];
        for two in ribbon.rungs.windows(2) {
            mark(
                mask,
                &mut covered,
                [two[0].left, two[0].right, two[1].right],
            );
            mark(mask, &mut covered, [two[0].left, two[1].right, two[1].left]);
        }
        let seen = mask.filled().filter(|cell| covered[*cell]).count();
        number(seen) / number(mask.filled().count())
    }

    #[test]
    fn a_ribbon_covers_its_blade_with_any_number_of_steps() {
        let bent = [[60.0, 256.0], [70.0, 60.0], [220.0, 40.0]];
        let hanging = [[60.0, 256.0], [120.0, -120.0], [200.0, 150.0]];
        for line in [bent, hanging] {
            let (mask, blade) = blade(line, |share| 8.0 * (1.0 - 0.9 * share * share));
            for steps in FEWEST_STEPS..=MOST_STEPS {
                let ribbon = blade.ribbon(steps);
                assert_eq!(ribbon.rungs.len(), steps + 1);
                // With three steps the first of them turns too sharply for an edge that stays near to it.
                let least = if steps == FEWEST_STEPS { 0.9 } else { 0.98 };
                let covered = covered(&mask, &ribbon);
                assert!(covered > least, "{covered} by {steps} steps of {line:?}");
                assert!(ribbon.rungs.is_sorted_by(|low, high| low.far < high.far));
            }
            assert!(blade.error(5) < blade.error(4) && blade.error(4) < blade.error(3));
            assert!(blade.ribbon(5).is_pointed);
        }
    }

    #[test]
    fn a_ribbon_is_hardly_wider_than_a_straight_blade() {
        let sheet = Sheet::from(256, 256, |x, y| (122..134).contains(&x) && y > 20);
        let (_, blade) = measured(&sheet);
        let ribbon = blade.ribbon(3);
        assert!(!ribbon.is_pointed);
        for rung in &ribbon.rungs {
            let wide = length(minus(rung.right, rung.left));
            assert!((10.0..15.0).contains(&wide), "{rung:?}");
            assert!(rung.left[0] < rung.right[0]);
        }
        let foot = ribbon.rungs[0];
        assert_eq!([foot.left[1], foot.right[1]], [256.0, 256.0]);
    }

    #[test]
    fn a_stem_is_as_wide_as_the_picture_and_not_as_its_ribbon() {
        let (_, blade) = blade([[100.0, 256.0], [100.0, 100.0], [160.0, 20.0]], |_| 7.0);
        for steps in [3, 5] {
            let stem = blade.stem(steps);
            assert_eq!(stem.len(), steps + 1);
            // Its end is round.
            let sides = &stem[..steps];
            assert!(
                sides.iter().all(|ring| (5.0..=9.0).contains(&ring.half)),
                "{stem:?}"
            );
        }
    }

    #[test]
    fn a_triangle_marks_the_cells_in_it_whichever_way_it_turns() {
        let sheet = Sheet::from(200, 200, |x, _| x < 100);
        let mask = Mask::of(&sheet.picture(), [1.0, 1.0], FINEST).unwrap();
        let corners = [[10.0, 10.0], [20.0, 10.0], [10.0, 20.0]];
        for order in [[0, 1, 2], [0, 2, 1]] {
            let mut covered = vec![false; mask.cells.len()];
            mark(&mask, &mut covered, order.map(|corner| corners[corner]));
            let count = covered.iter().filter(|cell| **cell).count();
            assert!((45..=55).contains(&count), "{count}");
            assert!(covered[mask.at(11, 11).unwrap()] && !covered[mask.at(19, 19).unwrap()]);
        }
        let mut covered = vec![false; mask.cells.len()];
        mark(&mask, &mut covered, [[10.0, 10.0]; 3]);
        assert!(!covered.contains(&true));
    }
}
