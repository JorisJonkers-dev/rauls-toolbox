// SPDX-License-Identifier: GPL-3.0-only
//! A tree from the picture of the whole tree and that of its leaves.
//!
//! The narrow part from the ground up is wood: a round trunk, and branches where it forks. The rest is the crown. Its outline
//! turned around its middle gives a body, and leaves fill that, more of them at the outside. Leaves are only where the picture
//! has some, so from the front the crown has the outline of the picture and its larger holes.
//!
//! It is not the tree of the picture from every side. From where the picture was taken it is close, and from the others it is
//! a tree.

use crate::blades::{Blade, Wanted, find};
use crate::chance::{Chance, spread};
use crate::leaf::seen;
use crate::mask::{BESIDE, Mask, is_block};
use crate::picture::{Picture, Reason};
use crate::ribbon::{FEWEST_STEPS, MOST_STEPS, Measured, Ring};
use crate::shape::{Corner, Shape};
use crate::vector::{
    Flat, Solid, cross, length, minus, mix, number, plus, right_of, short, times, unit, whole,
};
use crate::web::{Web, rows};

/// A tree has at most so many triangles, its wood and its leaves together.
pub const MOST_TRIANGLES: usize = 2_500;
/// It has at most so many branches that the picture shows, its trunk among them.
const MOST_BRANCHES: usize = 14;
/// So many branches are made up inside of a crown.
const INNER_BRANCHES: usize = 6;
/// A tree without leaves whose branches cover less of the picture than this keeps its cards.
const LEAST_COVERED: f64 = 0.85;
/// Wood is at most so many times as wide as the trunk. It is that where it forks.
const WIDER: f64 = 2.5;
/// The mask of a tree needs no finer look.
const FINEST: i32 = 256;
/// Each leaf has so many triangles: a card whose middle comes out.
const LEAF: usize = 4;
/// All leaves together have so many times the size of the crown in the picture.
const LAYERS: f64 = 6.5;
/// A gap between leaves is filled when it is at most twice so wide, for each length of the side of the crown.
const GAP: f64 = 0.03;
/// The colours of the crown are taken from so many bands, one above the other.
const BANDS: usize = 12;

/// The corners of a round stem: how far to the right and to the front.
const SIX: [Flat; 6] = [
    [1.0, 0.0],
    [0.5, HALF_OF_ROOT_3],
    [-0.5, HALF_OF_ROOT_3],
    [-1.0, 0.0],
    [-0.5, -HALF_OF_ROOT_3],
    [0.5, -HALF_OF_ROOT_3],
];
const FOUR: [Flat; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
const HALF_OF_ROOT_3: f64 = 0.866_025_403_784_438_6;

/// A solid tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    /// The trunk and the branches. Their places in the picture are those in the picture of the whole tree.
    pub wood: Shape,
    /// The leaves. Their places are those in the picture of the leaves. Their [`Corner::tint`] gives them the colours of the
    /// picture of the whole tree at that height. A tree without leaves has none.
    pub leaves: Shape,
}

/// Makes a tree of the picture of the whole tree on a card of this size, and of the picture of its leaves.
///
/// # Errors
/// The reason why the picture has to keep its cards.
pub fn tree(
    whole: &Picture<'_>,
    leaves: Option<&Picture<'_>>,
    size: [f32; 2],
) -> Result<Tree, Reason> {
    let mask = Mask::of(whole, size, FINEST)?;
    let pieces = mask.pieces(true);
    let filled = mask.filled().count();
    if is_block(&pieces.all, filled) {
        return Err(Reason::OneBlock);
    }
    let web = Web::of(&mask, &pieces);
    let Wood {
        nodes: mut is_wood,
        cells: mut is_bark,
    } = wood(whole, &mask, &web);
    let mut crown: Vec<usize> = mask
        .filled()
        .filter(|cell| !is_wood[web.of[*cell] as usize])
        .collect();
    if crown.len() * 10 < filled {
        // A few thick places of the branches are no crown.
        is_wood.fill(true);
        is_bark.clone_from(&mask.cells);
        crown.clear();
    }
    let [lowest, highest] = rows(&mask);
    let height = f64::from(lowest - highest + 1);
    let wanted = Wanted {
        height,
        most: MOST_BRANCHES,
        is_grass: false,
    };
    let found = find(&mask, &web, |node| is_wood[node], wanted);
    let mut maker = Maker {
        mask: &mask,
        is_bark,
        seed: mask.seed(),
        lowest: f64::from(lowest + 1),
        wood: Shape::default(),
    };
    if crown.is_empty() {
        if maker.covered(&web, &found.blades) < LEAST_COVERED * number(filled) {
            return Err(Reason::TooManyBlades);
        }
        maker.branches(&web, &found.blades, None);
        return Ok(Tree {
            wood: maker.wood,
            leaves: Shape::default(),
        });
    }
    let leaves = leaves.ok_or(Reason::NoLeaves)?;
    let leaf = Leaf::of(leaves)?;
    let crown = Crown::of(&mask, &crown, maker.seed);
    let trunk = maker.branches(&web, &found.blades, Some(&crown));
    maker.inner(&crown, trunk);
    let colours = colours(whole, &mask, &crown);
    let leaves = maker.leaves(&crown, &leaf, &colours);
    Ok(Tree {
        wood: maker.wood,
        leaves,
    })
}

/// What is wood in the picture.
struct Wood {
    /// Which nodes are.
    nodes: Vec<bool>,
    /// Which cells of them have the colour of bark. A leaf in front of a branch does not.
    cells: Vec<bool>,
}

/// Finds the wood: all nodes that are narrow and have the colour of the trunk, from the ground up.
fn wood(picture: &Picture<'_>, mask: &Mask, web: &Web) -> Wood {
    let all = 0..web.nodes.len();
    let steps = web
        .nodes
        .iter()
        .map(|node| node.step + 1)
        .max()
        .unwrap_or(1);
    let low = all
        .clone()
        .filter(|node| web.nodes[*node].step <= steps / 8);
    let mut widths: Vec<f64> = low.map(|node| web.width(node)).collect();
    widths.sort_by(f64::total_cmp);
    let trunk = widths.get(widths.len() / 2).copied().unwrap_or(0.0);
    let narrow = |node: usize| web.width(node) <= trunk * WIDER;
    let mut nodes: Vec<Mean> = all.clone().map(|_| Mean::default()).collect();
    let pixel = |cell: usize| mask.in_picture(mask.middle(cell));
    for cell in mask.filled() {
        nodes[web.of[cell] as usize].add(picture, pixel(cell));
    }
    let foot = |node: usize| web.below[node].is_empty() && web.nodes[node].step == 0;
    let sum = |is_part: &dyn Fn(usize) -> bool| {
        let parts = all.clone().filter(|node| is_part(*node));
        parts.fold(Mean::default(), |sum, node| sum.with(&nodes[node]))
    };
    let bark = sum(&|node| web.nodes[node].step <= steps / 8);
    let leaves = sum(&|node| !narrow(node));
    // A tree without leaves has hardly a wide place, and all of it is wood.
    let has_leaves = leaves.count * 10 > sum(&|_| true).count;
    let (bark, leaves) = (bark.mean(), leaves.mean());
    let is_bark = |of: &Mean| match (of.mean(), bark, leaves) {
        (Some(own), Some(bark), Some(leaves)) if has_leaves => {
            length(minus(own, bark)) <= length(minus(own, leaves))
        }
        _ => true,
    };
    // A crown that reaches the ground has no trunk that is seen.
    let is_trunk = trunk < web.step * f64::from(steps) * 0.3;
    let mut is_wood = vec![false; web.nodes.len()];
    let mut next: Vec<usize> = all.clone().filter(|node| is_trunk && foot(*node)).collect();
    for node in &next {
        is_wood[*node] = true;
    }
    while let Some(node) = next.pop() {
        for (above, _) in &web.above[node] {
            if !is_wood[*above] && narrow(*above) && is_bark(&nodes[*above]) {
                is_wood[*above] = true;
                next.push(*above);
            }
        }
    }
    let mut cells = vec![false; mask.cells.len()];
    for cell in mask.filled().filter(|cell| is_wood[web.of[*cell] as usize]) {
        let mut own = Mean::default();
        own.add(picture, pixel(cell));
        cells[cell] = is_bark(&own);
    }
    Wood {
        nodes: is_wood,
        cells,
    }
}

/// The body that the leaves fill. Lengths are in cells.
struct Crown {
    /// For each row from the first one: the left and the right end of its outline.
    rows: Vec<Flat>,
    first: i32,
    /// Its cells, and how far they are from the edge of the crown in the picture.
    cells: Vec<usize>,
    to_edge: Vec<u32>,
    /// How far it goes to the front and to the back at 8 heights, for each length that it should.
    lumps: [[f64; 2]; 8],
    middle: Flat,
}

impl Crown {
    fn of(mask: &Mask, cells: &[usize], seed: u64) -> Self {
        let place = |cell: &usize| mask.place(*cell);
        let first = cells.iter().map(|cell| place(cell)[1]).min().unwrap_or(0);
        let last = cells.iter().map(|cell| place(cell)[1]).max().unwrap_or(0);
        let mut rows = vec![[f64::INFINITY, 0.0]; (last - first + 1).unsigned_abs() as usize];
        for cell in cells {
            let [x, y] = place(cell);
            let row = &mut rows[(y - first).unsigned_abs() as usize];
            *row = [row[0].min(f64::from(x)), row[1].max(f64::from(x) + 1.0)];
        }
        // A row without a leaf is as wide as that before it.
        for row in 1..rows.len() {
            if rows[row][0] > rows[row][1] {
                rows[row] = rows[row - 1];
            }
        }
        let around = (rows.len() / 24).max(1);
        let smooth = |row: usize| {
            let near = &rows[row.saturating_sub(around)..(row + around + 1).min(rows.len())];
            times(
                near.iter().fold([0.0; 2], |sum, row| plus(sum, *row)),
                1.0 / number(near.len()),
            )
        };
        let mut only = mask.clone();
        only.cells.fill(false);
        for cell in cells {
            only.cells[*cell] = true;
        }
        let mut chance = Chance::new(seed, 77);
        let sum = cells
            .iter()
            .fold([0.0; 2], |sum, cell| plus(sum, mask.middle(*cell)));
        Self {
            rows: (0..rows.len()).map(smooth).collect(),
            first,
            cells: cells.to_vec(),
            to_edge: closed(only, cells.len()),
            lumps: std::array::from_fn(|_| [chance.between(0.7, 1.05), chance.between(0.7, 1.05)]),
            middle: times(sum, 1.0 / number(cells.len())),
        }
    }

    fn row(&self, y: f64) -> Flat {
        let row = whole(y) - self.first;
        self.rows[(row.max(0).unsigned_abs() as usize).min(self.rows.len() - 1)]
    }

    /// How far the body goes to the front (or, with a `side` below 0, to the back) at a place of the picture.
    fn depth(&self, [x, y]: Flat, side: f64) -> f64 {
        let [left, right] = self.row(y);
        let (middle, half) = (f64::midpoint(left, right), (right - left) / 2.0);
        let off = x - middle;
        let round = (half * half - off * off).max(0.0).sqrt();
        let up = ((y - f64::from(self.first)) / number(self.rows.len()) * 7.0).clamp(0.0, 6.999);
        let lump = whole(up).unsigned_abs() as usize;
        let side = usize::from(side < 0.0);
        let share = up - number(lump);
        round * (self.lumps[lump][side] * (1.0 - share) + self.lumps[lump + 1][side] * share)
    }

    /// How far a cell is from the edge of the crown.
    fn edge(&self, cell: usize) -> f64 {
        f64::from(self.to_edge[cell]) / f64::from(BESIDE)
    }

    fn top(&self) -> f64 {
        f64::from(self.first)
    }

    fn high(&self) -> f64 {
        number(self.rows.len())
    }
}

/// How far each cell is from the edge of a crown, when the small gaps between its leaves count as filled.
fn closed(mut crown: Mask, cells: usize) -> Vec<u32> {
    let gap = whole(number(cells).sqrt() * GAP * f64::from(BESIDE)).unsigned_abs();
    crown.cells.iter_mut().for_each(|cell| *cell = !*cell);
    let to_leaf = crown.to_empty(gap + 1);
    for (cell, far) in crown.cells.iter_mut().zip(to_leaf) {
        *cell = far <= gap;
    }
    let mut to_edge = crown.to_empty(gap);
    for far in &mut to_edge {
        *far = far.saturating_sub(gap);
    }
    to_edge
}

/// The picture of the leaves.
struct Leaf {
    /// The places in the picture of the card around what is seen: lower left, lower right, upper left, upper right.
    picture: [[f32; 2]; 4],
    /// How wide the card is for each length of its height.
    wide: f64,
    /// Which share of the card is filled.
    filled: f64,
    /// The mean of the squares of each colour.
    colour: Solid,
}

impl Leaf {
    fn of(picture: &Picture<'_>) -> Result<Self, Reason> {
        picture.check()?;
        let [left, top, right, bottom] = picture.part;
        // Its pixels are square, because nobody says how large a leaf is.
        #[expect(
            clippy::cast_precision_loss,
            reason = "a picture has at most 16,384 pixels to a side"
        )]
        let size = [
            picture.width as f32 * (right - left),
            picture.height as f32 * (bottom - top),
        ];
        let mask = Mask::of(picture, size, 128).map_err(|reason| match reason {
            Reason::BrokenPicture => reason,
            _ => Reason::NoLeaves,
        })?;
        let [from, to] = seen(&mask);
        let [wide, high] = minus(to, from);
        let at = |x: f64, y: f64| mask.in_picture([x, y]);
        let mut colour = Mean::default();
        mask.filled()
            .for_each(|cell| colour.add(picture, mask.in_picture(mask.middle(cell))));
        Ok(Self {
            picture: [
                at(from[0], to[1]),
                at(to[0], to[1]),
                at(from[0], from[1]),
                at(to[0], from[1]),
            ],
            wide: wide / high,
            filled: number(mask.filled().count()) / (wide * high),
            colour: colour.mean().unwrap_or([1.0; 3]),
        })
    }
}

/// The mean of the squares of colours. A square is near to how much light a colour of a picture stands for.
#[derive(Default)]
struct Mean {
    sum: Solid,
    count: usize,
}

impl Mean {
    fn add(&mut self, picture: &Picture<'_>, at: [f32; 2]) {
        let pixel = |share: f32, pixels: u32| {
            let pixel = whole(f64::from(share) * f64::from(pixels));
            pixel.unsigned_abs().min(pixels - 1) as usize
        };
        let at =
            pixel(at[1], picture.height) * picture.width as usize + pixel(at[0], picture.width);
        let rgba = &picture.rgba[at * 4..at * 4 + 4];
        if rgba[3] >= picture.cutoff {
            let colour = [rgba[0], rgba[1], rgba[2]].map(|side| f64::from(side) / 255.0);
            self.sum = plus(self.sum, colour.map(|side| side * side));
            self.count += 1;
        }
    }

    fn with(self, other: &Self) -> Self {
        Self {
            sum: plus(self.sum, other.sum),
            count: self.count + other.count,
        }
    }

    fn mean(&self) -> Option<Solid> {
        (self.count > 0).then(|| times(self.sum, 1.0 / number(self.count)))
    }
}

/// The colour of the crown in each band from the top.
fn colours(picture: &Picture<'_>, mask: &Mask, crown: &Crown) -> Vec<Solid> {
    let mut bands: Vec<Mean> = (0..BANDS).map(|_| Mean::default()).collect();
    let mut all = Mean::default();
    for cell in &crown.cells {
        let at = mask.middle(*cell);
        let band = whole((at[1] - crown.top()) / crown.high() * number(BANDS));
        let picked = mask.in_picture(at);
        bands[(band.unsigned_abs() as usize).min(BANDS - 1)].add(picture, picked);
        all.add(picture, picked);
    }
    let all = all.mean().unwrap_or([1.0; 3]);
    bands
        .iter()
        .map(|band| band.mean().unwrap_or(all))
        .collect()
}

/// One place of a stem that is being made.
#[derive(Debug, Clone, Copy)]
struct Turn {
    /// To the right, up and to the front, in cells from the middle of the lower edge of the card.
    middle: Solid,
    /// To the right of the way up, 1 long.
    across: Solid,
    half: f64,
    bark: Bark,
    far: f64,
}

/// Where bark is in the picture: the middle of a piece of it, and the way from there to its right edge.
type Bark = [Flat; 2];

/// Where the trunk goes into the crown, and the bark of the picture from its foot up to there.
struct Trunk {
    top: Turn,
    bark: Vec<Bark>,
}

impl Trunk {
    /// The bark after so many steps from the top. It goes down the trunk and up again, because neighbours fit together.
    fn bark(&self, steps: usize) -> Bark {
        let last = self.bark.len() - 1;
        if last == 0 {
            return self.bark[0];
        }
        let at = steps % (2 * last);
        self.bark[at.abs_diff(last)]
    }
}

struct Maker<'a> {
    mask: &'a Mask,
    /// Which cells of the picture are wood.
    is_bark: Vec<bool>,
    seed: u64,
    lowest: f64,
    wood: Shape,
}

impl Maker<'_> {
    /// A point of the picture so far in front, in cells from the middle of the lower edge of the card.
    fn solid(&self, [x, y]: Flat, front: f64) -> Solid {
        [
            x - f64::from(self.mask.wide) / 2.0,
            f64::from(self.mask.high) - y,
            front,
        ]
    }

    /// Whether all is wood between two pieces of bark.
    fn is_wood(&self, from: Bark, to: Bark) -> bool {
        (0..=6_u32).all(|up| {
            let [middle, right] = [0, 1].map(|side| mix(from[side], to[side], f64::from(up) / 6.0));
            [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(|side| {
                let [x, y] = plus(middle, times(right, side)).map(whole);
                self.mask.at(x, y).is_some_and(|cell| self.is_bark[cell])
            })
        })
    }

    /// The bark for each place of a stem: that which is there in the picture, as wide as it can be.
    ///
    /// Beside the stem the picture is see-through or has leaves. Where there is no way around that, the bark from before comes
    /// again.
    fn barks(&self, rings: &[Ring]) -> Vec<Bark> {
        let mut barks: Vec<Bark> = Vec::new();
        for (at, ring) in rings.iter().enumerate() {
            let up = right_of(ring.across);
            // The ends are at the edge of what is wood, so they look a little inwards.
            let inwards = if at == 0 {
                -0.6
            } else if at + 1 == rings.len() {
                0.6
            } else {
                0.0
            };
            let middle = plus(ring.middle, times(up, inwards));
            let tries =
                [0.8, 0.55, 0.3, 0.1].map(|share| [middle, times(ring.across, ring.half * share)]);
            let before = at.checked_sub(1).map(|before| barks[before]);
            let good = tries
                .into_iter()
                .find(|bark| self.is_wood(before.unwrap_or(*bark), *bark));
            barks.push(good.unwrap_or(match at {
                0 => [middle, [0.0; 2]],
                1 => barks[0],
                _ => barks[at - 2],
            }));
        }
        barks
    }

    /// How many cells the branches cover.
    fn covered(&self, web: &Web, blades: &[Blade]) -> f64 {
        let mut covered = vec![false; self.mask.cells.len()];
        for blade in blades {
            for two in Measured::of(self.mask, web, blade)
                .stem(MOST_STEPS)
                .windows(2)
            {
                let edge = |ring: &Ring, side: f64| {
                    plus(ring.middle, times(ring.across, ring.half * side))
                };
                let [low, high] = [&two[0], &two[1]];
                let corners = [
                    edge(low, -1.0),
                    edge(low, 1.0),
                    edge(high, 1.0),
                    edge(high, -1.0),
                ];
                crate::ribbon::mark(
                    self.mask,
                    &mut covered,
                    [corners[0], corners[1], corners[2]],
                );
                crate::ribbon::mark(
                    self.mask,
                    &mut covered,
                    [corners[0], corners[2], corners[3]],
                );
            }
        }
        number(self.mask.filled().filter(|cell| covered[*cell]).count())
    }

    /// Makes the trunk and the branches that the picture shows, and says where the trunk ends.
    fn branches(&mut self, web: &Web, blades: &[Blade], crown: Option<&Crown>) -> Option<Trunk> {
        let mut trunk = None;
        // How far in front the middle of each is at its root and at its end.
        let mut fronts: Vec<[f64; 2]> = Vec::new();
        for (number_of, blade) in blades.iter().enumerate() {
            let measured = Measured::of(self.mask, web, blade);
            let rings = measured.stem(if number_of == 0 {
                MOST_STEPS
            } else {
                FEWEST_STEPS
            });
            let (from, to) = (rings[0], rings[rings.len() - 1]);
            let stem = blade.on.filter(|on| *on < number_of);
            let root = stem.map_or(0.0, |on| {
                let steps = f64::from(blade.first.saturating_sub(blades[on].first));
                let share = (steps / number(blades[on].line.len())).min(1.0);
                fronts[on][0] + (fronts[on][1] - fronts[on][0]) * share * share
            });
            // A branch goes as far to the front or to the back as a branch in the picture goes to a side.
            let long = length(minus(to.middle, from.middle));
            let lean = if number_of == 0 { 0.08 } else { 0.75 };
            let mut end = root + spread(self.seed, number_of) * long * lean;
            if let Some(crown) = crown {
                let most = crown.depth(to.middle, end) * 0.7;
                end = end.clamp(-most, most);
            }
            fronts.push([root, end]);
            let barks = self.barks(&rings);
            let turns: Vec<Turn> = rings
                .iter()
                .zip(&barks)
                .map(|(ring, bark)| {
                    let front = root + (end - root) * ring.share * ring.share;
                    Turn {
                        middle: self.solid(ring.middle, front),
                        across: [ring.across[0], -ring.across[1], 0.0],
                        half: ring.half.max(0.5),
                        bark: *bark,
                        far: ring.far,
                    }
                })
                .collect();
            let is_pointed = to.half < from.half * 0.4 && crown.is_none();
            self.stem(&turns, &SIX, is_pointed, number_of);
            if number_of == 0 {
                trunk = Some(Trunk {
                    top: turns[turns.len() - 1],
                    bark: barks,
                });
            }
        }
        trunk
    }

    /// Makes the wood that is hidden in a crown: the rest of the trunk, and a few branches from it.
    fn inner(&mut self, crown: &Crown, trunk: Option<Trunk>) {
        let high = crown.high();
        let trunk = trunk.unwrap_or_else(|| self.hidden_trunk(crown));
        let top = crown.top() + high * 0.2;
        let foot = trunk.top;
        let foot_y = f64::from(self.mask.high) - foot.middle[1];
        let foot_x = foot.middle[0] + f64::from(self.mask.wide) / 2.0;
        let mut turns = vec![foot];
        for step in 1..=3 {
            let share = f64::from(step) / 3.0;
            let y = foot_y + (top.min(foot_y - 1.0) - foot_y) * share;
            let [left, right] = crown.row(y);
            let x = foot_x + (f64::midpoint(left, right) - foot_x) * share * 0.6;
            turns.push(Turn {
                middle: self.solid([x, y], foot.middle[2] * (1.0 - share)),
                across: [1.0, 0.0, 0.0],
                half: foot.half * (1.0 - 0.85 * share),
                bark: trunk.bark(turns.len()),
                far: foot.far + foot_y - y,
            });
        }
        for branch in 0..INNER_BRANCHES {
            let mut chance = Chance::new(self.seed, 500 + branch as u64);
            let share =
                (f64::from(u32::try_from(branch).unwrap_or(0)) + 0.5) / number(INNER_BRANCHES);
            let along = share * 2.6;
            let below = (whole(along).unsigned_abs() as usize).min(turns.len() - 2);
            let (low, up) = (turns[below], turns[below + 1]);
            let part = along - number(below);
            let from = mix(low.middle, up.middle, part);
            let half = (low.half + (up.half - low.half) * part) * 0.55;
            // Each goes another way around the trunk, a bit upwards.
            let out = unit(
                [
                    spread(self.seed, branch),
                    chance.side() * chance.between(0.3, 1.0),
                ],
                [1.0, 0.0],
            );
            let y = f64::from(self.mask.high) - from[1];
            let [left, right] = crown.row(y - high * 0.12);
            let far = (right - left) / 2.0 * chance.between(0.5, 0.75);
            let to = plus(
                from,
                [out[0] * far, high * chance.between(0.08, 0.2), out[1] * far],
            );
            let middle = plus(mix(from, to, 0.5), [0.0, high * 0.03, 0.0]);
            let across = unit(cross([0.0, 1.0, 0.0], minus(to, from)), [1.0, 0.0, 0.0]);
            let root = low.far + (up.far - low.far) * part;
            let turn = |at: Solid, half: f64, step: usize| Turn {
                middle: at,
                across,
                half,
                bark: trunk.bark(branch + step),
                far: root + length(minus(at, from)),
            };
            let branch_turns = [
                turn(from, half, 0),
                turn(middle, half * 0.6, 1),
                turn(to, 0.0, 2),
            ];
            self.stem(&branch_turns, &FOUR, true, 100 + branch);
        }
        self.stem(&turns, &SIX, false, 0);
    }

    /// A trunk for a crown that reaches the ground. Its bark has the colours of what is thickest at the foot of the crown.
    fn hidden_trunk(&self, crown: &Crown) -> Trunk {
        let [left, right] = crown.row(self.lowest - 1.0);
        let half = ((right - left) * 0.05).max(1.0);
        let is_low = |cell: &&usize| self.lowest - self.mask.middle(**cell)[1] < crown.high() / 4.0;
        let thickest = crown
            .cells
            .iter()
            .filter(is_low)
            .max_by_key(|cell| crown.to_edge[**cell]);
        let bark = [
            thickest.map_or(crown.middle, |cell| self.mask.middle(*cell)),
            [0.0; 2],
        ];
        let top = Turn {
            middle: self.solid([f64::midpoint(left, right), self.lowest], 0.0),
            across: [1.0, 0.0, 0.0],
            half,
            bark,
            far: 0.0,
        };
        Trunk {
            top,
            bark: vec![bark],
        }
    }

    /// Adds a round stem. Its corners from the front are at both ends of `across`.
    fn stem(&mut self, turns: &[Turn], round: &[Flat], is_pointed: bool, number_of: usize) {
        let last = turns.len() - 1;
        let own = short(Chance::new(self.seed, 200 + number_of as u64).share());
        let mut before: Vec<u32> = Vec::new();
        for (at, turn) in turns.iter().enumerate() {
            let way = minus(
                turns[(at + 1).min(last)].middle,
                turns[at.saturating_sub(1)].middle,
            );
            let up = unit(way, [0.0, 1.0, 0.0]);
            let front = unit(cross(turn.across, up), [0.0, 0.0, 1.0]);
            let corner = |place: Solid, normal: Solid, picture: Flat| Corner {
                place: times(place, self.mask.unit).map(short),
                normal: normal.map(short),
                picture: self.mask.in_picture(picture),
                tint: [1.0; 3],
                from_root: short(turn.far * self.mask.unit),
                loose: 0.0,
                own,
            };
            if is_pointed && at == last {
                let tip = self.wood.add(corner(turn.middle, up, turn.bark[0]));
                for side in 0..round.len() {
                    let next = (side + 1) % round.len();
                    self.wood.triangles.push([before[next], before[side], tip]);
                }
                return;
            }
            let ring: Vec<Corner> = round
                .iter()
                .map(|[right, to_front]| {
                    let normal = plus(times(turn.across, *right), times(front, *to_front));
                    let place = plus(turn.middle, times(normal, turn.half));
                    corner(
                        place,
                        normal,
                        plus(turn.bark[0], times(turn.bark[1], *right)),
                    )
                })
                .collect();
            let ring: Vec<u32> = ring
                .into_iter()
                .map(|corner| self.wood.add(corner))
                .collect();
            if !before.is_empty() {
                for side in 0..round.len() {
                    let next = (side + 1) % round.len();
                    self.wood
                        .add_four([before[next], before[side], ring[next], ring[side]]);
                }
            }
            before = ring;
        }
    }

    /// Fills the crown with leaves.
    fn leaves(&self, crown: &Crown, leaf: &Leaf, colours: &[Solid]) -> Shape {
        let count = MOST_TRIANGLES.saturating_sub(self.wood.triangles.len()) / LEAF;
        let area = number(crown.cells.len());
        // The side of a square leaf, so that all of them have the size of some layers.
        let square = (LAYERS * area / (number(count) * leaf.filled.max(0.1))).sqrt();
        let half = [
            square * leaf.wide.sqrt() / 2.0,
            square / leaf.wide.sqrt() / 2.0,
        ];
        let reach = half[0].min(half[1]);
        let mut shape = Shape::default();
        let mut made = 0;
        for number_of in 0..count * 6 {
            if made == count {
                break;
            }
            let mut chance = Chance::new(self.seed, 10_000 + number_of as u64);
            // Every cell comes once before one comes again, and neighbours come far from each other.
            let picked = f64::midpoint(spread(self.seed, number_of), 1.0) * area;
            let Some(cell) = crown.cells.get(whole(picked).unsigned_abs() as usize) else {
                continue;
            };
            let edge = crown.edge(*cell);
            // A leaf at the edge is smaller, so that it does not stand out of the picture.
            let scale = (edge / (reach * 0.75)).clamp(0.0, 1.0);
            if scale < 0.35 {
                continue;
            }
            let at = self.mask.middle(*cell);
            let side = chance.side();
            // The root moves them to the outside.
            let out = chance.share();
            let front = side * f64::midpoint(out, out.sqrt()) * crown.depth(at, side);
            let middle = self.solid(at, front);
            let heart = self.solid(crown.middle, 0.0);
            let out = unit(minus(middle, heart), [0.0, 1.0, 0.0]);
            let turned = std::array::from_fn(|_| chance.between(-0.8, 0.8));
            let normal = unit(plus(plus(out, turned), [0.0, 0.0, 0.5 * side]), out);
            let right = unit(cross([0.0, 1.0, 0.0], normal), [1.0, 0.0, 0.0]);
            // A bit to the left or to the right of upright.
            let roll = chance.between(-0.7, 0.7);
            let up = cross(normal, right);
            let right = unit(plus(right, times(up, roll)), right);
            let up = cross(normal, right);
            let band = (at[1] - crown.top()) / crown.high() * number(BANDS) - 0.5;
            let tint = tint(colours, band, leaf.colour);
            let far = (self.lowest - at[1]) + length([middle[0] - heart[0], front]) * 0.5;
            let own = short(chance.share());
            let corner = |[x, y]: Flat, bowl: f64, picture: [f32; 2], loose: f32| {
                let place = plus(
                    plus(middle, times(right, x * half[0] * scale)),
                    plus(
                        times(up, y * half[1] * scale),
                        times(normal, bowl * reach * scale),
                    ),
                );
                let round = unit(minus(place, heart), out);
                Corner {
                    place: times(place, self.mask.unit).map(short),
                    normal: unit(mix(normal, round, 0.8), round).map(short),
                    picture,
                    tint,
                    from_root: short(far * self.mask.unit),
                    loose,
                    own,
                }
            };
            let [low_left, low_right, up_left, up_right] = leaf.picture;
            let centre = std::array::from_fn(|side| f32::midpoint(low_left[side], up_right[side]));
            let middle = shape.add(corner([0.0, 0.0], 0.3, centre, 0.4));
            let around = [
                shape.add(corner([-1.0, -1.0], -0.15, low_left, 1.0)),
                shape.add(corner([1.0, -1.0], -0.15, low_right, 1.0)),
                shape.add(corner([1.0, 1.0], -0.15, up_right, 1.0)),
                shape.add(corner([-1.0, 1.0], -0.15, up_left, 1.0)),
            ];
            for side in 0..4 {
                shape
                    .triangles
                    .push([around[side], around[(side + 1) % 4], middle]);
            }
            made += 1;
        }
        shape
    }
}

/// With what the colour of a leaf is multiplied, so that it has that of the crown at this height.
fn tint(colours: &[Solid], band: f64, leaf: Solid) -> [f32; 3] {
    let band = band.clamp(0.0, number(colours.len() - 1));
    let low = (whole(band).unsigned_abs() as usize).min(colours.len() - 1);
    let high = (low + 1).min(colours.len() - 1);
    let colour = mix(colours[low], colours[high], band - number(low));
    std::array::from_fn(|side| short((colour[side] / leaf[side].max(1e-3)).clamp(0.3, 3.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::look::{View, compare, width};
    use crate::tests::made::{self, Sheet};
    use crate::tests::{check, print, turned_right};

    const SIZE: [f32; 2] = [5.0, 6.0];

    fn leafy() -> (Sheet, Sheet, Tree) {
        let (whole, leaf) = (made::tree(512, 5), made::leaves(128, 9));
        let made = tree(&whole.picture(), Some(&leaf.picture()), SIZE).unwrap();
        (whole, leaf, made)
    }

    #[test]
    fn a_tree_has_the_outline_of_its_picture_and_stays_within_its_triangles() {
        let leaf = made::leaves(128, 9);
        for whole in [made::tree(512, 5), made::tree(512, 12), made::fir(512)] {
            let made = tree(&whole.picture(), Some(&leaf.picture()), SIZE).unwrap();
            let count = made.wood.triangles.len() + made.leaves.triangles.len();
            assert!((2_000..=MOST_TRIANGLES).contains(&count), "{count}");
            check(&made.wood);
            check(&made.leaves);
            assert!(
                turned_right(&made.wood) > 0.97,
                "{}",
                turned_right(&made.wood)
            );
            let shapes = [(&made.wood, &whole), (&made.leaves, &leaf)];
            let [covered, beside] = compare(&shapes, &whole, SIZE, 4);
            assert!(covered > 0.95 && beside < 0.05, "{covered} {beside}");
            let [front, side] = [View::Front, View::Side].map(|view| width(&shapes, view, SIZE));
            assert!(
                side > front * 0.7 && side < front * 1.15,
                "{side} of {front}"
            );
        }
    }

    #[test]
    fn the_trunk_is_round_and_as_wide_as_in_the_picture() {
        let (_, _, made) = leafy();
        let foot: Vec<_> = made
            .wood
            .corners
            .iter()
            .filter(|corner| corner.place[1] < 0.01)
            .collect();
        assert_eq!(foot.len(), 6);
        let across = |side: usize| {
            let sides = foot.iter().map(|corner| corner.place[side]);
            sides.clone().fold(f32::MIN, f32::max) - sides.fold(f32::MAX, f32::min)
        };
        // It is drawn 0.068 wide of 5.
        assert!((across(0) - 0.34).abs() < 0.05, "{}", across(0));
        assert!((across(2) / across(0) - 0.866).abs() < 0.01);
        assert!(
            foot.iter()
                .all(|corner| corner.from_root == 0.0 && corner.loose == 0.0)
        );
    }

    #[test]
    fn wood_shows_bark_and_no_leaf_or_sky() {
        let (whole, _, made) = leafy();
        for triangle in &made.wood.triangles {
            let corners = triangle.map(|corner| made.wood.corners[corner as usize].picture);
            let at =
                |side: usize| corners.iter().map(|corner| corner[side]).sum::<f32>() / 3.0 * 512.0;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is in the picture"
            )]
            let (x, y) = (at(0) as u32, at(1) as u32);
            assert!(whole.is_seen(x, y), "{x} {y}");
            let pixel = ((y * 512 + x) * 4) as usize;
            assert!(
                whole.rgba[pixel] > whole.rgba[pixel + 1],
                "{x} {y} is green"
            );
        }
    }

    #[test]
    fn leaves_take_the_colour_of_the_crown_at_their_height() {
        // A crown that is red above and blue below, and grey leaves.
        let mut whole = made::fir(256);
        for (pixel, rgba) in whole.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let colour = if pixel / 256 < 128 {
                [200, 20, 20]
            } else {
                [20, 20, 200]
            };
            rgba[..3].copy_from_slice(&colour);
        }
        let leaf = Sheet::from(64, 64, |x, y| x > 8 && y > 8 && x + y < 100);
        let made = tree(&whole.picture(), Some(&leaf.picture()), SIZE).unwrap();
        for corner in &made.leaves.corners {
            let [red, _, blue] = corner.tint;
            if corner.place[1] > 4.0 {
                assert!(red > blue * 3.0, "{corner:?}");
            } else if corner.place[1] < 2.0 {
                assert!(blue > red * 3.0, "{corner:?}");
            }
        }
    }

    #[test]
    fn a_tree_without_leaves_is_wood_alone() {
        let whole = made::bare_tree(512);
        let made = tree(&whole.picture(), None, [4.0, 6.0]).unwrap();
        assert_eq!(made.leaves, Shape::default());
        let mut stems: Vec<u32> = made
            .wood
            .corners
            .iter()
            .map(|corner| corner.own.to_bits())
            .collect();
        stems.dedup();
        assert_eq!(stems.len(), 4);
        check(&made.wood);
        let [covered, beside] = compare(&[(&made.wood, &whole)], &whole, [4.0, 6.0], 1);
        assert!(covered > 0.95 && beside < 0.1, "{covered} {beside}");
        // Its branches go to the front and to the back too.
        let side = width(&[(&made.wood, &whole)], View::Side, [4.0, 6.0]);
        assert!(side > 0.6, "{side}");
    }

    #[test]
    fn a_picture_that_makes_no_tree_keeps_its_cards_and_says_why() {
        let leaf = made::leaves(128, 9);
        let why = |whole: &Sheet, leaf: Option<&Sheet>| {
            let leaf = leaf.map(Sheet::picture);
            tree(&whole.picture(), leaf.as_ref(), SIZE).unwrap_err()
        };
        let whole = made::tree(256, 5);
        assert_eq!(why(&whole, None), Reason::NoLeaves);
        assert_eq!(why(&whole, Some(&Sheet::empty(32, 32))), Reason::NoLeaves);
        let cut = Sheet {
            rgba: vec![0; 5],
            ..Sheet::empty(32, 32)
        };
        assert_eq!(why(&whole, Some(&cut)), Reason::BrokenPicture);
        let sign = Sheet::from(256, 256, |x, y| (40..200).contains(&x) && y > 30);
        assert_eq!(why(&sign, Some(&leaf)), Reason::OneBlock);
        assert_eq!(
            why(&Sheet::empty(256, 256), Some(&leaf)),
            Reason::NothingToSee
        );
        // A bare tree with more twigs than there may be branches.
        let mut twigs = Sheet::empty(512, 512);
        for twig in 0..40 {
            let x = 6.0 + 12.5 * f64::from(twig);
            twigs.stroke(
                [[256.0, 512.0], [x, 300.0], [x, 5.0]],
                |_| 2.0,
                [0.4, 0.3, 0.2],
            );
        }
        assert_eq!(why(&twigs, None), Reason::TooManyBlades);
    }

    #[test]
    fn a_branch_starts_at_the_depth_of_its_stem() {
        let whole = made::bare_tree(512);
        let made = tree(&whole.picture(), None, [4.0, 6.0]).unwrap();
        let mut groups: std::collections::BTreeMap<(u32, u32), Vec<&Corner>> =
            std::collections::BTreeMap::new();
        for corner in &made.wood.corners {
            groups
                .entry((corner.own.to_bits(), corner.from_root.to_bits()))
                .or_default()
                .push(corner);
        }
        let mut rings: std::collections::BTreeMap<u32, Vec<(f32, [f32; 3])>> =
            std::collections::BTreeMap::new();
        for ((own, far), corners) in groups {
            if corners.len() != 6 {
                continue;
            }
            let middle = [0, 1, 2].map(|axis| {
                let sum: f64 = corners
                    .iter()
                    .map(|corner| f64::from(corner.place[axis]))
                    .sum();
                short(sum / number(corners.len()))
            });
            rings
                .entry(own)
                .or_default()
                .push((f32::from_bits(far), middle));
        }
        let trunk = rings
            .iter()
            .find(|(_, rings)| rings.iter().any(|(far, _)| *far == 0.0))
            .map(|(own, _)| *own)
            .unwrap();
        let stem = &rings[&trunk];
        for (own, branches) in &rings {
            if *own == trunk {
                continue;
            }
            let root = branches
                .iter()
                .min_by(|one, other| one.0.total_cmp(&other.0))
                .unwrap();
            let near = stem
                .iter()
                .min_by(|one, other| {
                    (one.1[1] - root.1[1])
                        .abs()
                        .total_cmp(&(other.1[1] - root.1[1]).abs())
                })
                .unwrap();
            assert!(
                (root.1[2] - near.1[2]).abs() < 0.02,
                "branch {own}: root {:?}, stem {:?}",
                root.1,
                near.1
            );
        }
    }

    #[test]
    fn the_same_pictures_give_the_same_tree_on_every_machine() {
        let (_, _, made) = leafy();
        assert_eq!(print(&made.wood), 6_051_236_242_289_604_901);
        assert_eq!(print(&made.leaves), 12_758_951_476_181_108_198);
    }
}
