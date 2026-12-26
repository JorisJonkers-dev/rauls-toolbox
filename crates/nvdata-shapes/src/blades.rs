// SPDX-License-Identifier: GPL-3.0-only
//! Finds the blades of a plant in the web of its nodes.
//!
//! Every end of the plant is followed down to the ground, the farthest first, as straight as it goes. A way that is too
//! short to be a blade is a bump on another one. Where a way meets one that was there before, three things can be:
//!
//! - they cross, and each goes on to its own foot;
//! - the plant is as wide there as both together, so they stand side by side down to the ground;
//! - it is not, so the shorter one is a branch of the other.

use crate::mask::{Mask, NONE};
use crate::vector::{Flat, dot, length, minus, mix, number, plus, right_of, times, unit, whole};
use crate::web::Web;

/// A way along the plant is a blade when it has so much of the height of the plant for itself.
const SHORTEST: f64 = 0.05;
/// Two blades stand side by side when the plant is as wide as this share of both.
const BESIDE: f64 = 0.6;
/// The way back over which a direction is measured, in steps.
const LOOK_BACK: usize = 4;
/// All ways to the ground together may be so long for each cell of the mask. A tuft of 40 blades needs less than one, and
/// only a maze needs more.
const LONGEST: usize = 16;

/// One blade of the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Blade {
    /// The step of the web at which it begins. It is that of the stem for a branch.
    pub first: u32,
    /// Its middle line: one point for each step from the first one on.
    pub line: Vec<Flat>,
    /// The cells that it has to cover.
    pub cells: Vec<usize>,
    /// The blade that it grows from.
    pub on: Option<usize>,
    /// How wide it is in the middle, in cells.
    pub width: f64,
}

impl Blade {
    /// The step after its last one.
    pub fn end(&self) -> u32 {
        self.first + u32::try_from(self.line.len()).unwrap_or(0)
    }

    /// Its middle at a step of the web, or at the end that is nearer to it.
    pub fn at(&self, step: u32) -> Flat {
        let last = self.line.len().saturating_sub(1);
        self.line[(step.saturating_sub(self.first) as usize).min(last)]
    }
}

struct Way {
    /// From the root to the end.
    nodes: Vec<usize>,
    on: Option<usize>,
    width: f64,
}

/// The blades of a plant, the longest first.
#[derive(Debug)]
pub struct Found {
    pub blades: Vec<Blade>,
    /// Whether there are more than were asked for, or so many short ones that the picture is a maze.
    pub has_more: bool,
}

/// What to look for.
#[derive(Debug, Clone, Copy)]
pub struct Wanted {
    /// The height of the plant in cells.
    pub height: f64,
    /// The most blades that are of use.
    pub most: usize,
    /// Whether blades can stand side by side. The branches of a tree do not: there is one trunk.
    pub is_grass: bool,
}

/// Finds the blades. `is_part` says which nodes may be part of one.
pub fn find(mask: &Mask, web: &Web, is_part: impl Fn(usize) -> bool, wanted: Wanted) -> Found {
    let mut order: Vec<usize> = (0..web.nodes.len()).filter(|node| is_part(*node)).collect();
    order.sort_by_key(|node| (std::cmp::Reverse(web.nodes[*node].step), *node));
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); web.nodes.len()];
    let mut is_bump = vec![false; web.nodes.len()];
    let mut ways: Vec<Way> = Vec::new();
    let mut has_more = false;
    let mut left = mask.cells.len() * LONGEST;
    for end in order {
        if is_bump[end] || !on[end].is_empty() {
            continue;
        }
        let nodes = down(web, end, &on);
        let Some(rest) = left.checked_sub(nodes.len()) else {
            has_more = true;
            break;
        };
        left = rest;
        let free: Vec<usize> = nodes
            .iter()
            .copied()
            .filter(|node| on[*node].is_empty())
            .collect();
        let widths: Vec<f64> = free.iter().map(|node| web.width(*node)).collect();
        let width = middle_of(widths);
        if number(free.len()) * web.step < (wanted.height * SHORTEST).max(width) {
            // The first blade of a piece stays, however short it is.
            let has_neighbour = free.len() < nodes.len()
                || web.above[end].iter().any(|(node, _)| !on[*node].is_empty());
            if has_neighbour {
                for node in free {
                    is_bump[node] = true;
                }
                continue;
            }
        }
        if ways.len() == wanted.most {
            has_more = true;
            break;
        }
        let way = root(web, nodes, width, &on, &ways, wanted.is_grass);
        for node in &way.nodes {
            on[*node].push(ways.len());
        }
        ways.push(way);
    }
    let lines = lines(web, &ways, &on);
    let cells = share_out(mask, web, &is_part, &ways, &on, &lines);
    let parts = ways.into_iter().zip(lines).zip(cells);
    let blades = parts.map(|((way, line), cells)| Blade {
        first: web.nodes[way.nodes[0]].step,
        line: smooth(line),
        cells,
        on: way.on,
        width: way.width,
    });
    let blades = blades.collect();
    Found { blades, has_more }
}

fn middle_of(mut numbers: Vec<f64>) -> f64 {
    numbers.sort_by(f64::total_cmp);
    numbers.get(numbers.len() / 2).copied().unwrap_or(0.0)
}

/// The nodes from an end down to the ground, as straight as they go.
fn down(web: &Web, end: usize, on: &[Vec<usize>]) -> Vec<usize> {
    let mut nodes = vec![end];
    // Where this way came into one that others are in too, and how it went before. In there the middle is that of all of them,
    // so it does not say how this one goes.
    let mut before: Option<(Flat, Flat)> = None;
    loop {
        let node = nodes[nodes.len() - 1];
        let here = web.nodes[node].middle;
        let back = web.nodes[nodes[nodes.len().saturating_sub(LOOK_BACK + 1)]].middle;
        let (from, way) = before.unwrap_or((here, unit(minus(here, back), [0.0; 2])));
        let score = |(other, touching): (usize, u32)| {
            let next = unit(minus(web.nodes[other].middle, from), [0.0; 2]);
            // A node that nobody has yet is a little better, and so is one that touches more.
            let is_free = if on[other].is_empty() { 0.2 } else { 0.0 };
            dot(way, next) + is_free + 0.1 * f64::from(touching.min(30)) / 30.0
        };
        let mut best: Option<(usize, f64)> = None;
        for below in &web.below[node] {
            let score = score(*below);
            if best.is_none_or(|(_, least)| score > least) {
                best = Some((below.0, score));
            }
        }
        let Some((below, _)) = best else {
            return nodes;
        };
        if web.below[node].len() > 1 {
            before = None;
        }
        if web.above[below].len() > 1 && before.is_none() && nodes.len() > 1 {
            before = Some((here, way));
        }
        nodes.push(below);
    }
}

/// Decides where a way ends that goes down from an end: at the ground, or at the blade that it is a branch of.
fn root(
    web: &Web,
    nodes: Vec<usize>,
    width: f64,
    on: &[Vec<usize>],
    ways: &[Way],
    is_grass: bool,
) -> Way {
    let has_own_foot = nodes.last().is_some_and(|node| on[*node].is_empty());
    let last_free = nodes.iter().rposition(|node| on[*node].is_empty());
    let shared = &nodes[last_free.map_or(0, |last| last + 1)..];
    let has_room = |node: &&usize| {
        let others = on[**node].iter().map(|way| ways[*way].width).sum::<f64>();
        web.width(**node) >= (others + width) * BESIDE
    };
    let roomy = shared.iter().filter(has_room).count();
    let is_beside = has_own_foot || (is_grass && roomy * 2 >= shared.len());
    let on = (!is_beside).then(|| on[shared[0]][0]);
    let keep = if is_beside {
        nodes.len()
    } else {
        // It begins in the stem.
        nodes.len() - shared.len() + 1
    };
    let mut nodes = nodes;
    nodes.truncate(keep);
    nodes.reverse();
    Way { nodes, on, width }
}

/// The middle line of each way: a point for each of its nodes.
fn lines(web: &Web, ways: &[Way], on: &[Vec<usize>]) -> Vec<Vec<Flat>> {
    let middle = |node: usize| web.nodes[node].middle;
    let mut lines: Vec<Vec<Flat>> = ways
        .iter()
        .map(|way| way.nodes.iter().map(|node| middle(*node)).collect())
        .collect();
    // From above, so that each blade is on the same side of its neighbour as one step higher.
    let mut shared: Vec<usize> = (0..web.nodes.len())
        .filter(|node| on[*node].len() > 1)
        .collect();
    shared.sort_by_key(|node| (std::cmp::Reverse(web.nodes[*node].step), *node));
    for node in shared {
        let position = |way: usize| {
            let first = web.nodes[ways[way].nodes[0]].step;
            (web.nodes[node].step - first) as usize
        };
        // A branch begins in the middle of its stem, and is no neighbour there.
        let is_beside = |way: &usize| ways[*way].on.is_none() || position(*way) > 0;
        let mut beside: Vec<usize> = on[node].iter().copied().filter(is_beside).collect();
        if beside.len() < 2 {
            continue;
        }
        let mean = |others: &[(usize, u32)]| {
            let sum = others
                .iter()
                .fold([0.0; 2], |sum, (other, _)| plus(sum, middle(*other)));
            (!others.is_empty()).then(|| times(sum, 1.0 / number(others.len())))
        };
        let above = mean(&web.above[node]).unwrap_or(middle(node));
        let below = mean(&web.below[node]).unwrap_or(middle(node));
        let across = right_of(unit(minus(above, below), [0.0, -1.0]));
        let side = |way: usize| {
            let line = &lines[way];
            dot(line[(position(way) + 1).min(line.len() - 1)], across)
        };
        beside.sort_by(|one, other| side(*one).total_cmp(&side(*other)).then(one.cmp(other)));
        let all: f64 = beside.iter().map(|way| ways[*way].width).sum();
        let mut so_far = 0.0;
        for way in beside {
            let own = ways[way].width;
            let share = (so_far + own / 2.0) / all.max(1e-9) - 0.5;
            so_far += own;
            let place = position(way);
            lines[way][place] = plus(middle(node), times(across, share * web.width(node)));
        }
    }
    // Where two cross, each goes straight on.
    for (way, line) in ways.iter().zip(&mut lines) {
        let is_free = |place: &usize| on[way.nodes[*place]].len() == 1;
        let free: Vec<usize> = (0..line.len()).filter(is_free).collect();
        for two in free.windows(2) {
            let (from, to) = (two[0], two[1]);
            for place in from + 1..to {
                let share = number(place - from) / number(to - from);
                line[place] = mix(line[from], line[to], share);
            }
        }
    }
    lines
}

/// Takes the steps out of a line.
fn smooth(mut line: Vec<Flat>) -> Vec<Flat> {
    for _ in 0..3 {
        let before = line.clone();
        for place in 1..line.len().saturating_sub(1) {
            let around = mix(before[place - 1], before[place + 1], 0.5);
            line[place] = mix(before[place], around, 0.5);
        }
    }
    line
}

/// Gives each cell to the blade that is nearest to it.
fn share_out(
    mask: &Mask,
    web: &Web,
    is_part: impl Fn(usize) -> bool,
    ways: &[Way],
    on: &[Vec<usize>],
    lines: &[Vec<Flat>],
) -> Vec<Vec<usize>> {
    // A bump belongs to the nearest node with a blade.
    let mut heir = vec![NONE as usize; web.nodes.len()];
    let mut next: Vec<usize> = (0..web.nodes.len())
        .filter(|node| !on[*node].is_empty())
        .collect();
    for node in &next {
        heir[*node] = *node;
    }
    while !next.is_empty() {
        for node in std::mem::take(&mut next) {
            for (other, _) in web.above[node].iter().chain(&web.below[node]) {
                if heir[*other] == NONE as usize && is_part(*other) {
                    heir[*other] = heir[node];
                    next.push(*other);
                }
            }
        }
    }
    let mut cells = vec![Vec::new(); ways.len()];
    for cell in mask.filled() {
        let node = heir[web.of[cell] as usize];
        if node == NONE as usize {
            continue;
        }
        let mut best = (on[node][0], f64::INFINITY);
        if on[node].len() > 1 {
            for way in &on[node] {
                let first = web.nodes[ways[*way].nodes[0]].step;
                let middle = lines[*way][(web.nodes[node].step - first) as usize];
                let away = length(minus(mask.middle(cell), middle)) / ways[*way].width.max(1.0);
                if away < best.1 {
                    best = (*way, away);
                }
            }
        }
        cells[best.0].push(cell);
    }
    cells
}

/// Makes at most `most` blades of them: the two that fit best into one ribbon become one, again and again.
///
/// The gap between them stays see-through, because the picture is. But a piece of a third blade in the gap is seen twice from
/// the side, and is cut off at the edge of the ribbon. So such a pair is taken last.
pub fn bundle(mask: &Mask, blades: Vec<Blade>, most: usize) -> Vec<Blade> {
    let count = blades.len();
    if count <= most.max(1) {
        return blades;
    }
    // Whose each cell is, and which blade the one with this number has become.
    let mut owner = vec![NONE as usize; mask.cells.len()];
    for (number, blade) in blades.iter().enumerate() {
        blade.cells.iter().for_each(|cell| owner[*cell] = number);
    }
    let mut now: Vec<usize> = (0..count).collect();
    let mut blades: Vec<Option<Blade>> = blades.into_iter().map(Some).collect();
    let mut wastes = vec![f64::INFINITY; count * count];
    let mut changed: Vec<usize> = (0..count).collect();
    for _ in most.max(1)..count {
        for one in 0..count {
            for other in one + 1..count {
                if !changed.contains(&one) && !changed.contains(&other) {
                    continue;
                }
                wastes[one * count + other] = match (&blades[one], &blades[other]) {
                    (Some(first), Some(second)) => {
                        let is_foreign = |at: Flat| {
                            let owner = mask.at(whole(at[0]), whole(at[1])).map(|cell| owner[cell]);
                            owner.is_some_and(|owner| {
                                owner != NONE as usize && now[owner] != one && now[owner] != other
                            })
                        };
                        waste(first, second, is_foreign)
                    }
                    _ => f64::INFINITY,
                };
            }
        }
        let least = (0..count * count).min_by(|one, other| wastes[*one].total_cmp(&wastes[*other]));
        let Some((one, other)) = least.map(|pair| (pair / count, pair % count)) else {
            break;
        };
        if let (Some(second), Some(first)) = (blades[other].take(), &mut blades[one]) {
            join(first, second);
            first.on = first.on.filter(|on| *on != other && *on != one);
        }
        for number in now.iter_mut().filter(|number| **number == other) {
            *number = one;
        }
        for blade in blades.iter_mut().flatten() {
            if blade.on == Some(other) {
                blade.on = Some(one);
            }
        }
        changed = vec![one, other];
    }
    // The numbers of those that are left.
    let mut numbers = vec![0; count];
    let mut next = 0;
    for (number, blade) in numbers.iter_mut().zip(&blades) {
        *number = next;
        next += usize::from(blade.is_some());
    }
    let mut blades: Vec<Blade> = blades.into_iter().flatten().collect();
    for blade in &mut blades {
        blade.on = blade.on.map(|on| numbers[on]);
    }
    blades
}

/// How much a ribbon around both would show that is not theirs.
fn waste(one: &Blade, other: &Blade, is_foreign: impl Fn(Flat) -> bool) -> f64 {
    let (low, high) = (one.first.min(other.first), one.end().max(other.end()));
    let mut sum = 0.0;
    for step in low..high {
        let (from, to) = (one.at(step), other.at(step));
        let gap = (length(minus(from, to)) - f64::midpoint(one.width, other.width)).max(0.0);
        let looks = 0..8_u32;
        let foreign =
            looks.filter(|look| is_foreign(mix(from, to, (f64::from(*look) + 0.5) / 8.0)));
        sum += gap * (1.0 + 0.5 * number(foreign.count()));
    }
    // Each step is as long in both, so cells for each step and each cell of width are its length.
    let step = number(one.cells.len()) / (number(one.line.len()) * one.width).max(1e-9);
    sum * step + 0.5 * number(one.cells.len().min(other.cells.len()))
}

fn join(one: &mut Blade, other: Blade) {
    let (low, high) = (one.first.min(other.first), one.end().max(other.end()));
    let both = (one.width + other.width).max(1e-9);
    let is_in = |blade: &Blade, step| (blade.first..blade.end()).contains(&step);
    let line = (low..high).map(|step| match (is_in(one, step), is_in(&other, step)) {
        (true, false) => one.at(step),
        (false, true) => other.at(step),
        _ => mix(one.at(step), other.at(step), other.width / both),
    });
    let line = smooth(line.collect());
    if other.first < one.first {
        one.on = other.on;
    }
    one.line = line;
    one.first = low;
    one.width = both;
    one.cells.extend(other.cells);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mask::FINEST;
    use crate::tests::made::{self, Sheet};

    fn found(sheet: &Sheet, is_grass: bool) -> (Mask, Found) {
        let mask = Mask::of(&sheet.picture(), [1.0, 1.0], FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        let [low, high] = crate::web::rows(&mask);
        let height = f64::from(low - high);
        let found = find(
            &mask,
            &web,
            |_| true,
            Wanted {
                height,
                most: 40,
                is_grass,
            },
        );
        (mask, found)
    }

    /// Straight strokes: from where to where, and how wide.
    fn strokes(all: &[([f64; 2], [f64; 2], f64)]) -> Sheet {
        let mut sheet = Sheet::empty(256, 256);
        for (from, to, wide) in all {
            let over = mix(*from, *to, 0.5);
            sheet.stroke([*from, over, *to], |_| wide / 2.0, [0.5; 3]);
        }
        sheet
    }

    #[test]
    fn as_many_blades_are_found_as_were_drawn() {
        for count in 1..=14 {
            for seed in 1..4 {
                let (mask, found) = found(&made::tuft(512, count, seed), true);
                assert_eq!(number(found.blades.len()), f64::from(count), "seed {seed}");
                assert!(!found.has_more);
                let cells: usize = found.blades.iter().map(|blade| blade.cells.len()).sum();
                assert_eq!(cells, mask.filled().count());
            }
        }
    }

    #[test]
    fn two_blades_that_cross_go_on_to_their_own_feet() {
        let sheet = strokes(&[
            ([60.0, 256.0], [200.0, 20.0], 10.0),
            ([200.0, 256.0], [60.0, 40.0], 10.0),
        ]);
        let (_, found) = found(&sheet, true);
        assert_eq!(found.blades.len(), 2);
        for blade in &found.blades {
            let (foot, tip) = (blade.line[0], blade.line[blade.line.len() - 1]);
            assert!((foot[0] < 128.0) != (tip[0] < 128.0), "{foot:?} {tip:?}");
            // It goes straight through the crossing.
            for (at, point) in blade.line.iter().enumerate() {
                let straight = mix(foot, tip, number(at) / number(blade.line.len() - 1));
                assert!(
                    length(minus(*point, straight)) < 8.0,
                    "{at}: {point:?} {straight:?}"
                );
            }
        }
    }

    #[test]
    fn a_thin_stem_has_branches_and_a_wide_foot_has_blades() {
        // Two arms on a stem that is as wide as one of them.
        let branched = strokes(&[
            ([128.0, 256.0], [128.0, 20.0], 10.0),
            ([128.0, 160.0], [220.0, 80.0], 10.0),
        ]);
        let (_, one) = found(&branched, true);
        assert_eq!(one.blades.len(), 2);
        assert_eq!([one.blades[0].on, one.blades[1].on], [None, Some(0)]);
        assert!(length(minus(one.blades[1].line[0], [128.0, 160.0])) < 16.0);
        // The same two arms on a foot that is as wide as both.
        let wide = strokes(&[
            ([123.0, 256.0], [123.0, 20.0], 10.0),
            ([133.0, 256.0], [133.0, 150.0], 10.0),
            ([133.0, 160.0], [220.0, 80.0], 10.0),
        ]);
        let (_, two) = found(&wide, true);
        assert_eq!(two.blades.len(), 2);
        assert!(
            two.blades
                .iter()
                .all(|blade| blade.on.is_none() && blade.first == 0)
        );
        assert!((two.blades[0].line[2][0] - two.blades[1].line[2][0]).abs() > 5.0);
        // A tree has one trunk there.
        let (_, tree) = found(&wide, false);
        assert_eq!(
            tree.blades
                .iter()
                .filter(|blade| blade.on.is_none())
                .count(),
            1
        );
    }

    #[test]
    fn a_bump_is_no_blade_and_its_cells_are_not_lost() {
        let sheet = strokes(&[
            ([128.0, 256.0], [128.0, 20.0], 16.0),
            ([134.0, 120.0], [142.0, 116.0], 6.0),
        ]);
        let (mask, found) = found(&sheet, true);
        assert_eq!(found.blades.len(), 1);
        assert_eq!(found.blades[0].cells.len(), mask.filled().count());
    }

    #[test]
    fn a_blade_that_hangs_over_is_followed_to_its_end() {
        let mut sheet = Sheet::empty(256, 256);
        let line = [[60.0, 256.0], [120.0, -120.0], [200.0, 150.0]];
        sheet.stroke(line, |_| 5.0, [0.5; 3]);
        let (_, found) = found(&sheet, true);
        assert_eq!(found.blades.len(), 1);
        let line = &found.blades[0].line;
        assert!(length(minus(line[line.len() - 1], [200.0, 150.0])) < 12.0);
    }

    #[test]
    fn a_bundle_keeps_every_cell_and_knows_its_stems() {
        let (mask, found) = found(&made::thick_tuft(512, 40, 21), true);
        let before: usize = found.blades.iter().map(|blade| blade.cells.len()).sum();
        assert!(found.blades.len() > 20);
        for most in [12, 3, 1] {
            let blades = bundle(&mask, found.blades.clone(), most);
            assert_eq!(blades.len(), most);
            assert_eq!(
                blades.iter().map(|blade| blade.cells.len()).sum::<usize>(),
                before
            );
            for (own, blade) in blades.iter().enumerate() {
                assert!(blade.on.is_none_or(|on| on < most && on != own));
                assert_ne!(blade.line.len(), 0);
            }
        }
        assert_eq!(bundle(&mask, found.blades.clone(), 40), found.blades);
    }

    #[test]
    fn no_more_blades_than_wanted_are_found_and_it_is_said() {
        let sheet = made::tuft(512, 9, 1);
        let mask = Mask::of(&sheet.picture(), [1.0, 1.0], FINEST).unwrap();
        let web = Web::of(&mask, &mask.pieces(true));
        let wanted = Wanted {
            height: 500.0,
            most: 4,
            is_grass: true,
        };
        let found = find(&mask, &web, |_| true, wanted);
        assert!(found.has_more);
        assert_eq!(found.blades.len(), 4);
        assert!(
            found
                .blades
                .is_sorted_by_key(|blade| std::cmp::Reverse(blade.end()))
        );
    }
}
