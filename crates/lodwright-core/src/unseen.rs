// SPDX-License-Identifier: GPL-3.0-only
//! Far land that nobody can see: land behind other land, for every eye in the world.
//!
//! Own design (`docs/components/lodwright/spec/terrain-lod.md`, section 7). The land is cut into square tiles. Of each tile
//! these heights are kept: below the first the tile hides everything whatever is drawn there, above the second there is no
//! eye, and for each level the one above which it draws nothing. A tile of a level is unseen when, for every tile that can
//! hold an eye, land between the two stands above every line from the one to the other. Every step errs to one side: a tile
//! that is called unseen is unseen, and one that is not may be.

use std::collections::{BTreeMap, HashMap};

use crate::land::CellHeights;
use crate::raster::CELL_INTERVALS;
use crate::terrain::{TerrainMesh, VERTEX_SPACING};
use crate::worldspace::Worldspace;

/// Height samples along the edge of a tile: a quarter of a cell.
const TILE_SAMPLES: usize = 8;
/// Tiles along the edge of a cell.
const TILES_PER_CELL: usize = CELL_INTERVALS / TILE_SAMPLES;
/// World units along the edge of a tile.
const TILE_UNITS: f32 = 8.0 * VERTEX_SPACING;

// Claim: the game loads the cells of a square of uGridsToLoad by uGridsToLoad cells round the player, and that number
// cannot be below 5. [documented] specs/original-faults/engine-bugs-tweaks-menus.md C39
/// The nearest tile whose eyes count, by its distance in tiles. The near land of the 3 by 3 cells round the player is there
/// already, so far land is looked at from the cell after the next, and two such cells have tiles that are so far apart.
/// The outer ring of the 5 by 5 cells counts as far land, because it may still be loading when he comes nearer.
const NEAREST: i32 = 5;

/// Cells that the land reaches beyond itself, so that an eye outside can stand for one at the edge.
const MARGIN_CELLS: i32 = 2;

/// How far from the cells of a child world the near land may be the child's, in cells: half of a grid of 11 by 11.
const CHILD_REACH: i32 = 5;

/// The parts that the directions of a quarter of the circle are cut into.
const SECTORS: usize = 8;

/// A height that is lost in the rounding of the sums, in world units.
const ROUNDING: f32 = 1.0;

/// The place that somebody can stand on above the land: the top of an object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Top {
    /// The middle of the object, in world units.
    pub at: [f32; 2],
    /// How far the object reaches to every side.
    pub radius: f32,
    /// The height of its highest point.
    pub height: f32,
}

/// Where the eyes of a world can be, and what the game draws round them.
#[derive(Debug, Clone, Copy)]
pub struct Sight<'a> {
    /// The world as the game loads it, which is the land under the player.
    pub near: &'a Worldspace,
    /// The worlds that can show the far land of this one.
    pub children: &'a [&'a Worldspace],
    /// The objects of all those worlds.
    pub tops: &'a [Top],
    /// How far above the land, the water or an object an eye can be, in world units.
    pub above: f32,
}

/// The lowest and the highest point that a tile has in one drawing of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// Nothing that is drawn is lower, and the tile is covered; minus infinity when it is not covered.
    pub low: f32,
    /// Nothing that is drawn is higher; minus infinity when nothing is.
    pub top: f32,
}

/// The land of a world as its tiles.
#[derive(Debug, Clone)]
pub struct Tiles {
    /// The cell of the first tile.
    origin: (i32, i32),
    width: i32,
    height: i32,
    /// The lowest that the land of each tile is in any drawing; minus infinity when it can be open.
    lows: Vec<f32>,
    /// For each level the highest point that it draws in each tile; minus infinity when it draws nothing.
    tops: BTreeMap<u32, Vec<f32>>,
    /// The highest place of an eye over each tile; minus infinity where nobody can be.
    eyes: Vec<f32>,
    /// Tiles with water over their land, in which the land around can be mirrored.
    water: Vec<bool>,
    highest_eye: f32,
}

impl Tiles {
    /// The tiles of the land `far`, which the far blocks are made of. What those blocks draw is added with [`Tiles::add`].
    /// `None` for a world without land.
    #[must_use]
    pub fn new(far: &Worldspace, sight: &Sight<'_>) -> Option<Self> {
        let b = far.bounds()?;
        let origin = (b.min_x - MARGIN_CELLS, b.min_y - MARGIN_CELLS);
        let tiles = |first: i32, last: i32| {
            (last - first + 1 + MARGIN_CELLS).saturating_mul(signed(TILES_PER_CELL))
        };
        let (width, height) = (tiles(origin.0, b.max_x), tiles(origin.1, b.max_y));
        let count = usize::try_from(i64::from(width) * i64::from(height)).ok()?;
        let mut out = Self {
            origin,
            width,
            height,
            lows: vec![f32::NEG_INFINITY; count],
            tops: BTreeMap::new(),
            eyes: vec![f32::NEG_INFINITY; count],
            water: vec![false; count],
            highest_eye: f32::NEG_INFINITY,
        };
        let mut outside = f32::NEG_INFINITY;
        for world in std::iter::once(&sight.near).chain(sight.children) {
            out.stand_on_land(world, sight.above, &mut outside);
        }
        for top in sight.tops.iter().filter(|t| t.height.is_finite()) {
            let tile = |v: f32, axis: i32| floor(v / TILE_UNITS) - axis * signed(TILES_PER_CELL);
            let of = |by: f32| {
                (
                    tile(top.at[0] + by, origin.0),
                    tile(top.at[1] + by, origin.1),
                )
            };
            let range = (of(-top.radius), of(top.radius));
            out.raise_eyes(range, top.height + sight.above, &mut outside);
        }
        // somebody beyond the tiles sees no more than somebody as high up at their edge
        for (i, eye) in out.eyes.iter_mut().enumerate() {
            let (x, y) = (signed(i) % width, signed(i) / width);
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                *eye = eye.max(outside);
            }
        }
        out.highest_eye = out.eyes.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for ((x, y), cell) in sight.near.cells() {
            // land that only one of the two draws hides nothing where the other is drawn
            if far.cell(x, y).is_some() && !sight.near.has_hidden_land(x, y) {
                out.for_tiles((x, y), |out, i, at| out.lows[i] = extent(cell, at).0);
            }
        }
        for child in sight.children {
            out.hide_less_near(child);
        }
        Some(out)
    }

    /// Calls `f` with the number and the place within the cell of every tile of `cell`.
    fn for_tiles(&mut self, cell: (i32, i32), f: impl Fn(&mut Self, usize, (usize, usize))) {
        let first = self.tile_of(cell);
        for y in 0..TILES_PER_CELL {
            for x in 0..TILES_PER_CELL {
                if let Some(i) = self.index((first.0 + signed(x), first.1 + signed(y))) {
                    f(self, i, (x, y));
                }
            }
        }
    }

    /// Eyes `above` the land and the water of `world`; `outside` takes the highest of those that are beyond the tiles.
    fn stand_on_land(&mut self, world: &Worldspace, above: f32, outside: &mut f32) {
        for ((x, y), cell) in world.cells() {
            let water = world.water_height(x, y).unwrap_or(f32::NEG_INFINITY);
            let first = self.tile_of((x, y));
            for i in 0..TILES_PER_CELL * TILES_PER_CELL {
                let at = (i % TILES_PER_CELL, i / TILES_PER_CELL);
                let (low, top) = extent(cell, at);
                let wet = water > low;
                let tile = (first.0 + signed(at.0), first.1 + signed(at.1));
                let eye = if wet { top.max(water) } else { top } + above;
                self.raise_eyes((tile, tile), eye, outside);
                if let Some(i) = self.index(tile).filter(|_| wet) {
                    self.water[i] = true;
                }
            }
        }
    }

    /// Puts an eye at the height `eye` in every tile from `from` to `to`.
    fn raise_eyes(&mut self, (from, to): ((i32, i32), (i32, i32)), eye: f32, outside: &mut f32) {
        if from.0 < 0 || from.1 < 0 || to.0 >= self.width || to.1 >= self.height {
            *outside = outside.max(eye);
        }
        for y in from.1.max(0)..=to.1.min(self.height - 1) {
            for x in from.0.max(0)..=to.0.min(self.width - 1) {
                if let Some(i) = self.index((x, y)) {
                    self.eyes[i] = self.eyes[i].max(eye);
                }
            }
        }
    }

    /// The land near a player in the world `child` is the child's: where it is lower or not there, less is hidden.
    fn hide_less_near(&mut self, child: &Worldspace) {
        let cells: Vec<(i32, i32)> = child.recorded_cells().collect();
        let ends = |axis: fn(&(i32, i32)) -> i32| {
            let of = cells.iter().map(axis);
            of.clone().min().zip(of.max())
        };
        let (Some(xs), Some(ys)) = (ends(|c| c.0), ends(|c| c.1)) else {
            return;
        };
        let grown = |(first, last): (i32, i32), origin: i32, tiles: i32| {
            let end = origin + tiles / signed(TILES_PER_CELL) - 1;
            (first - CHILD_REACH).max(origin)..=(last + CHILD_REACH).min(end)
        };
        for y in grown(ys, self.origin.1, self.height) {
            for x in grown(xs, self.origin.0, self.width) {
                let cell = child.cell(x, y).filter(|_| !child.has_hidden_land(x, y));
                self.for_tiles((x, y), |out, i, at| {
                    let low = cell.map_or(f32::NEG_INFINITY, |c| extent(c, at).0);
                    out.lows[i] = out.lows[i].min(low);
                });
            }
        }
    }

    /// Adds what a block of `level` draws that starts at `cell`: `spans` of [`spans_of`].
    pub fn add(&mut self, cell: (i32, i32), level: u32, spans: &[Span]) {
        let across = level as usize * TILES_PER_CELL;
        let first = self.tile_of(cell);
        let nothing = || vec![f32::NEG_INFINITY; self.lows.len()];
        let mut tops = self.tops.remove(&level).unwrap_or_else(nothing);
        for (i, span) in spans.iter().enumerate() {
            let at = (first.0 + signed(i % across), first.1 + signed(i / across));
            if let Some(i) = self.index(at) {
                self.lows[i] = self.lows[i].min(span.low);
                tops[i] = tops[i].max(span.top);
            }
        }
        self.tops.insert(level, tops);
    }

    fn tile_of(&self, cell: (i32, i32)) -> (i32, i32) {
        let per = signed(TILES_PER_CELL);
        let of = |v: i32, origin: i32| v.saturating_sub(origin).saturating_mul(per);
        (of(cell.0, self.origin.0), of(cell.1, self.origin.1))
    }

    fn index(&self, (x, y): (i32, i32)) -> Option<usize> {
        let inside = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        inside.then(|| usize::try_from(y * self.width + x).ok())?
    }

    /// Rows of tiles.
    #[must_use]
    pub fn rows(&self) -> usize {
        usize::try_from(self.height).unwrap_or(0)
    }

    /// The levels that blocks were added of.
    #[must_use]
    pub fn levels(&self) -> Vec<u32> {
        self.tops.keys().copied().collect()
    }

    /// Of which tiles of row `y` nobody can see what `level` draws.
    #[must_use]
    pub fn unseen_row(&self, level: u32, y: usize) -> Vec<bool> {
        let tops = self.tops.get(&level);
        let unseen = |at: (i32, i32)| {
            let top = self.index(at).zip(tops).map(|(i, tops)| tops[i]);
            top.is_some_and(|top| self.unseen(at, top)) && !self.near_water(at)
        };
        (0..self.width).map(|x| unseen((x, signed(y)))).collect()
    }

    /// Whether water is so near that somebody far away can see the tile in it.
    fn near_water(&self, (x, y): (i32, i32)) -> bool {
        let near = 1 - NEAREST..NEAREST;
        near.clone().any(|dy| {
            near.clone()
                .filter_map(|dx| self.index((x + dx, y + dy)))
                .any(|i| self.water[i])
        })
    }

    /// Whether every line from an eye to what is drawn in the tile `at`, up to the height `top`, meets land before it.
    fn unseen(&self, at: (i32, i32), top: f32) -> bool {
        if !top.is_finite() {
            return false;
        }
        let top = top + ROUNDING;
        let mut open: Vec<Bundle> = Axis::ALL
            .into_iter()
            .flat_map(|axis| (0..SECTORS).map(move |sector| Bundle::new(axis, sector)))
            .collect();
        for ring in 1.. {
            if open.is_empty() {
                break;
            }
            let mut seen = false;
            open.retain_mut(|bundle| {
                if self.index(bundle.axis.at(at, ring, 0)).is_none() {
                    // beyond the tiles there is nobody
                    return false;
                }
                if ring >= NEAREST {
                    seen |= !bundle.hides(top, self.eye_in(at, bundle, ring), ring);
                    // land that hides the highest eye of the world here hides every one behind it
                    if bundle.hides(top, self.highest_eye, ring) {
                        return false;
                    }
                }
                self.raise(bundle, at, ring, top);
                true
            });
            if seen {
                return false;
            }
        }
        true
    }

    /// The highest eye in the tiles of a bundle that are `ring` tiles away.
    fn eye_in(&self, at: (i32, i32), bundle: &Bundle, ring: i32) -> f32 {
        let from = floor((bundle.from * real(ring)).ceil());
        let to = floor(bundle.to * real(ring));
        let eyes = (from..=to).filter_map(|side| self.index(bundle.axis.at(at, ring, side)));
        eyes.map(|i| self.eyes[i]).fold(f32::NEG_INFINITY, f32::max)
    }

    /// Takes the land `ring` tiles away into what hides the eyes behind it: the lowest point of all the tiles in which a
    /// line of the bundle can come into that ring.
    ///
    /// Take a line from anywhere in the tile to anywhere in a tile `r` out and `s` to the side, `s / r` being in the bundle.
    /// Where it comes into ring `k` it has gone a part `t` of its way, from `(k - 1) / r` to `k / r`. Its place to the side is
    /// then from `s t` to `s t + 1`, and it is no higher than a line that rises from `top` and has gone `k / r`.
    fn raise(&self, bundle: &mut Bundle, at: (i32, i32), ring: i32, top: f32) {
        let (near, far) = (real(ring - 1), real(ring));
        let first = floor((bundle.from * near).min(bundle.from * far));
        let last = floor(1.0 + (bundle.to * near).max(bundle.to * far));
        let tiles = (first..=last).filter_map(|side| self.index(bundle.axis.at(at, ring, side)));
        let low = tiles.map(|i| self.lows[i]).fold(f32::INFINITY, f32::min);
        if low.is_finite() {
            bundle.horizon = bundle.horizon.max((low - top) / far);
        }
    }
}

/// The lowest and the highest of the heights of one tile of a cell.
fn extent(cell: &CellHeights, (x, y): (usize, usize)) -> (f32, f32) {
    let (mut low, mut top) = (f32::INFINITY, f32::NEG_INFINITY);
    for sy in 0..=TILE_SAMPLES {
        for sx in 0..=TILE_SAMPLES {
            let h = cell.get(x * TILE_SAMPLES + sx, y * TILE_SAMPLES + sy);
            (low, top) = (low.min(h), top.max(h));
        }
    }
    (low, top)
}

/// The lines from a tile to the eyes in one sector of the directions.
struct Bundle {
    axis: Axis,
    /// The shares of the way along the axis that the lines go to the side: from 1 to the right to 1 to the left.
    from: f32,
    to: f32,
    /// The steepest rise, over a tile, that the land so far makes sure of.
    horizon: f32,
}

impl Bundle {
    fn new(axis: Axis, sector: usize) -> Self {
        let width = 2.0 / real(signed(SECTORS));
        let from = -1.0 + real(signed(sector)) * width;
        Self {
            axis,
            from,
            to: from + width,
            horizon: f32::NEG_INFINITY,
        }
    }

    /// Whether the land between hides everything up to `top` from an eye at the height `eye`, `ring` tiles away.
    fn hides(&self, top: f32, eye: f32, ring: i32) -> bool {
        eye == f32::NEG_INFINITY || self.horizon > ((eye - top) / real(ring)).max(0.0)
    }
}

/// One of the four ways out of a tile.
#[derive(Clone, Copy)]
enum Axis {
    East,
    West,
    North,
    South,
}

impl Axis {
    const ALL: [Self; 4] = [Self::East, Self::West, Self::North, Self::South];

    /// The tile that is `along` tiles out from `from` and `side` tiles to the side.
    fn at(self, from: (i32, i32), along: i32, side: i32) -> (i32, i32) {
        match self {
            Self::East => (from.0 + along, from.1 + side),
            Self::West => (from.0 - along, from.1 + side),
            Self::North => (from.0 + side, from.1 + along),
            Self::South => (from.0 + side, from.1 - along),
        }
    }
}

fn signed(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

#[allow(clippy::cast_precision_loss)] // tiles of a world: a few hundred
fn real(n: i32) -> f32 {
    n as f32
}

#[allow(clippy::cast_possible_truncation)] // tiles of a world: a few hundred
fn floor(v: f32) -> i32 {
    v.floor() as i32
}

/// The tiles of a block of `cells` cells that a face of its mesh lies in or touches, each with the lowest and the highest
/// point that the face has there.
fn tiles_of(
    face: &[[f32; 3]; 3],
    cells: u32,
) -> impl Iterator<Item = ((i32, i32), (f32, f32))> + '_ {
    let last = signed(cells as usize * TILES_PER_CELL) - 1;
    let range = move |axis: usize| {
        let of = |f: fn(f32, f32) -> f32| face.iter().map(|c| c[axis]).reduce(f);
        let (low, high) = (of(f32::min).unwrap_or(0.0), of(f32::max).unwrap_or(0.0));
        // a corner on the border of two tiles touches both
        let first = (low / TILE_UNITS).ceil() - 1.0;
        floor(first).clamp(0, last)..=floor(high / TILE_UNITS).clamp(0, last)
    };
    range(1)
        .flat_map(move |y| range(0).map(move |x| (x, y)))
        .filter_map(move |tile| Some((tile, heights_in(face, tile)?)))
}

/// The lowest and the highest point of the part of `face` that lies in `tile`; `None` when they do not touch.
fn heights_in(face: &[[f32; 3]; 3], tile: (i32, i32)) -> Option<(f32, f32)> {
    let mut part = face.to_vec();
    for (axis, first) in [real(tile.0), real(tile.1)].into_iter().enumerate() {
        for (border, way) in [(first, 1.0), (first + 1.0, -1.0)] {
            let within = |p: &[f32; 3]| (p[axis] - border * TILE_UNITS) * way;
            let next = part.iter().cycle().skip(1);
            let mut kept = Vec::with_capacity(part.len() + 1);
            for (a, b) in part.iter().zip(next) {
                let (from, to) = (within(a), within(b));
                if from >= 0.0 {
                    kept.push(*a);
                }
                if from * to < 0.0 {
                    let t = from / (from - to);
                    kept.push([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t));
                }
            }
            part = kept;
        }
    }
    let heights = || part.iter().map(|p| p[2]);
    heights().reduce(f32::min).zip(heights().reduce(f32::max))
}

/// Twice the area of a face seen from above, below zero when it turns to the right.
fn area(face: &[[f32; 3]; 3]) -> f32 {
    let [a, b, c] = face;
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// What `mesh`, a block of `cells` cells, draws in each of its tiles, row by row.
#[must_use]
pub fn spans_of(mesh: &TerrainMesh, cells: u32) -> Vec<Span> {
    let across = cells as usize * TILES_PER_CELL;
    let edge = real(signed(across)) * TILE_UNITS;
    let nothing = Span {
        low: f32::INFINITY,
        top: f32::NEG_INFINITY,
    };
    let mut spans = vec![nothing; across * across];
    // a skirt hangs down from the border and covers no ground
    let flat = |face: &[[f32; 3]; 3]| area(face).abs() >= 1.0;
    let corners_of = |tri: &[u16; 3]| tri.map(|i| mesh.vertices[usize::from(i)]);
    let sides = |tri: &[u16; 3]| [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
    let triangles = || {
        let all = mesh.indices.as_chunks::<3>().0.iter();
        all.filter(|tri| flat(&corners_of(tri)))
    };
    let mut uses: HashMap<(u16, u16), u8> = HashMap::new();
    for (a, b) in triangles().flat_map(sides) {
        *uses.entry((a.min(b), a.max(b))).or_default() += 1;
    }
    // a side that one face has alone, inside the block, is the edge of a hole
    let loose = |(a, b): (u16, u16)| {
        let (p, q) = (mesh.vertices[usize::from(a)], mesh.vertices[usize::from(b)]);
        let along_border = (0..2)
            .any(|axis| (p[axis] <= 0.0 && q[axis] <= 0.0) || (p[axis] >= edge && q[axis] >= edge));
        uses.get(&(a.min(b), a.max(b))) == Some(&1) && !along_border
    };
    for tri in triangles() {
        let face = corners_of(tri);
        let open = sides(tri).into_iter().any(loose);
        for (tile, (low, top)) in tiles_of(&face, cells) {
            let at = usize::try_from(tile.1)
                .ok()
                .zip(usize::try_from(tile.0).ok());
            if let Some(kept) = at.and_then(|(y, x)| spans.get_mut(y * across + x)) {
                kept.low = kept.low.min(if open { f32::NEG_INFINITY } else { low });
                kept.top = kept.top.max(top);
            }
        }
    }
    for span in &mut spans {
        if *span == nothing {
            span.low = f32::NEG_INFINITY;
        }
    }
    spans
}

/// The tiles of a world that nobody can see, for each level.
#[derive(Debug, Clone)]
pub struct Unseen {
    tiles: Tiles,
    hidden: BTreeMap<u32, Vec<bool>>,
}

impl Unseen {
    /// From the answers of [`Tiles::unseen_row`] for each level: every row, in order.
    #[must_use]
    pub fn new(tiles: Tiles, rows: impl IntoIterator<Item = (u32, Vec<Vec<bool>>)>) -> Self {
        let hidden = rows.into_iter().map(|(level, rows)| (level, rows.concat()));
        Self {
            hidden: hidden.collect(),
            tiles,
        }
    }

    fn hides(&self, level: u32, tile: (i32, i32)) -> bool {
        let of_level = self.hidden.get(&level).zip(self.tiles.index(tile));
        of_level.is_some_and(|(hidden, i)| hidden.get(i) == Some(&true))
    }

    /// The numbers of the unseen tiles of the block of `level` that starts at `cell`, counted row by row.
    #[must_use]
    pub fn of_block(&self, cell: (i32, i32), level: u32) -> Vec<u32> {
        let across = signed(level as usize * TILES_PER_CELL);
        let first = self.tiles.tile_of(cell);
        (0..across * across)
            .filter(|i| self.hides(level, (first.0 + i % across, first.1 + i / across)))
            .filter_map(|i| u32::try_from(i).ok())
            .collect()
    }

    /// `mesh`, the block of `level` that starts at `cell`, without the faces that lie in unseen tiles only. A face
    /// with a corner on the border of the block stays, so the border is the same as that of the block beside it. `None`
    /// when no face goes.
    #[must_use]
    pub fn cut(&self, mesh: &TerrainMesh, cell: (i32, i32), level: u32) -> Option<TerrainMesh> {
        let first = self.tiles.tile_of(cell);
        let edge = real(signed(level as usize * TILES_PER_CELL)) * TILE_UNITS;
        let on_border = |c: &[f32; 3]| c[..2].iter().any(|v| *v <= 0.0 || *v >= edge);
        crate::terrain::without_faces(mesh, |face| {
            !face.iter().any(on_border)
                && tiles_of(face, level)
                    .all(|((x, y), _)| self.hides(level, (first.0 + x, first.1 + y)))
        })
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss)] // samples and tiles of a small world
mod tests {
    use super::{
        Axis, Bundle, Sight, Span, TILE_UNITS, TILES_PER_CELL, Tiles, Top, Unseen, area, real,
        spans_of, tiles_of,
    };
    use crate::land::{CellHeights, decode_vhgt};
    use crate::raster::{BlockGrid, HeightRaster};
    use crate::terrain::{
        LevelSettings, MAX_VERTICES, TerrainMesh, TerrainSettings, build_block_mesh, without_faces,
    };
    use crate::worldspace::Worldspace;
    use lodwright_testkit::land::{Heights, encode_vhgt, hills_with_pits};
    use lodwright_testkit::rng::Rng;
    use lodwright_testkit::world::{SyntheticWorld, world_plugin};
    use lodwright_testkit::{covers, ids};
    use std::collections::BTreeMap;

    const CELLS: i32 = 16;

    fn world(land: impl Fn(i32, i32) -> Heights) -> Worldspace {
        let cells = (0..CELLS).flat_map(|x| (0..CELLS).map(move |y| (x, y)));
        let read = |heights: &Heights| decode_vhgt(&encode_vhgt(heights)).unwrap();
        Worldspace::from_cells(1, "Pits", cells.map(|(x, y)| ((x, y), read(&land(x, y)))))
    }

    fn faces(mesh: &TerrainMesh) -> impl Iterator<Item = [[f32; 3]; 3]> + '_ {
        let triangles = mesh.indices.as_chunks::<3>().0.iter();
        triangles.map(|tri| tri.map(|i| mesh.vertices[usize::from(i)]))
    }

    fn sight(near: &Worldspace) -> Sight<'_> {
        Sight {
            near,
            children: &[],
            tops: &[],
            above: 512.0,
        }
    }

    /// A level whose meshes have enough vertices to follow the pits.
    fn level(level: u32) -> LevelSettings {
        let all = TerrainSettings::default().levels;
        LevelSettings {
            quality: 10.0,
            max_vertices: MAX_VERTICES,
            ..all.into_iter().find(|l| l.level == level).unwrap()
        }
    }

    /// The meshes of a level with the first cells of their blocks.
    fn meshes(world: &Worldspace, of: &LevelSettings) -> Vec<((i32, i32), TerrainMesh)> {
        let grid = BlockGrid::anchored(of.level, (0, 0)).unwrap();
        let raster = HeightRaster::build(world, grid).unwrap().unwrap();
        let blocks = CELLS / i32::try_from(of.level).unwrap();
        (0..blocks * blocks)
            .map(|i| {
                let (x, y) = (i % blocks, i / blocks);
                let mesh = build_block_mesh(&raster, of, x, y).unwrap().1;
                let step = i32::try_from(of.level).unwrap();
                ((x * step, y * step), mesh)
            })
            .collect()
    }

    /// The tiles of `far` as `sight` sees them, with the blocks of two levels.
    fn tiles(far: &Worldspace, sight: &Sight<'_>) -> Tiles {
        let mut tiles = Tiles::new(far, sight).unwrap();
        for level in [level(4), level(16)] {
            for (cell, mesh) in meshes(far, &level) {
                tiles.add(cell, level.level, &spans_of(&mesh, level.level));
            }
        }
        tiles
    }

    fn unseen(tiles: Tiles) -> Unseen {
        let rows = |level| {
            (0..tiles.rows())
                .map(|y| tiles.unseen_row(level, y))
                .collect()
        };
        let rows: Vec<_> = tiles.levels().into_iter().map(|l| (l, rows(l))).collect();
        Unseen::new(tiles, rows)
    }

    /// The unseen tiles of the whole land, as the finest level draws it.
    fn hidden(far: &Worldspace, sight: &Sight<'_>) -> Vec<(i32, i32)> {
        of_level(&unseen(tiles(far, sight)), 4)
    }

    /// The unseen tiles of a level, counted from the first of the land.
    fn of_level(found: &Unseen, level: u32) -> Vec<(i32, i32)> {
        let step = i32::try_from(level).unwrap();
        let across = step * i32::try_from(TILES_PER_CELL).unwrap();
        let blocks = CELLS / step;
        let tiles_of = |i: i32| {
            let (x, y) = (i % blocks, i / blocks);
            let tiles = found.of_block((x * step, y * step), level).into_iter();
            tiles.map(move |t| {
                let t = i32::try_from(t).unwrap();
                (x * across + t % across, y * across + t / across)
            })
        };
        (0..blocks * blocks).flat_map(tiles_of).collect()
    }

    /// The parts of the way from `from` to `to`, each with the tile that it goes through.
    fn way(from: [f32; 2], to: [f32; 2]) -> Vec<(f32, (i32, i32))> {
        let mut at = vec![0.0, 1.0];
        for (a, b) in from.into_iter().zip(to) {
            let borders = super::floor(a.min(b)) + 1..=super::floor(a.max(b));
            at.extend(
                borders
                    .map(|v| (real(v) - a) / (b - a))
                    .filter(|t| t.is_finite()),
            );
        }
        at.sort_unstable_by(f32::total_cmp);
        let tile = |t: f32| [0, 1].map(|i| super::floor(from[i] + (to[i] - from[i]) * t));
        let parts = at.windows(2).filter(|w| w[1] > w[0]);
        parts
            .map(|w| (w[0], tile(f32::midpoint(w[0], w[1])).into()))
            .collect()
    }

    /// Walls with gaps round one tile, and one eye: lines from the eye to the tile are followed from tile to tile.
    #[test]
    fn no_line_slips_through_a_wall_that_is_said_to_hide_a_tile() {
        const ACROSS: i32 = 49;
        const WALL: f32 = 1000.0;
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let distance = |at: (i32, i32)| (at.0 - 24).abs().max((at.1 - 24).abs());
        let mut rng = Rng::new(11);
        let mut some = |below: i32| i32::try_from(rng.below(below.unsigned_abs())).unwrap();
        let mut hidden = 0;
        for _ in 0..6000 {
            let eye = (some(ACROSS), some(ACROSS));
            let away = distance(eye);
            if away < 5 {
                continue;
            }
            let wall = 1 + some(away - 1);
            // from far below the edge of the wall to a little above it
            let height = WALL * real(away) / real(wall) * real(some(110)) / 100.0;
            let all: Vec<_> = (0..ACROSS * ACROSS)
                .map(|i| (i % ACROSS, i / ACROSS))
                .collect();
            let mut low = |at: &(i32, i32)| match distance(*at) - wall {
                0 | 1 if some(4) > 0 => WALL,
                _ => 0.0,
            };
            let mut tiles = Tiles {
                origin: (0, 0),
                width: ACROSS,
                height: ACROSS,
                lows: all.iter().map(&mut low).collect(),
                tops: BTreeMap::new(),
                eyes: vec![f32::NEG_INFINITY; all.len()],
                water: vec![false; all.len()],
                highest_eye: height,
            };
            let at = tiles.index(eye).unwrap();
            tiles.eyes[at] = height;
            if !tiles.unseen((24, 24), 0.0) {
                continue;
            }
            hidden += 1;
            for _ in 0..60 {
                let mut within = |tile: (i32, i32)| {
                    [tile.0, tile.1].map(|first| real(first) + real(some(1001)) / 1000.0)
                };
                let (from, to) = (within((24, 24)), within(eye));
                let low = |tile| tiles.index(tile).map_or(0.0, |i| tiles.lows[i]);
                let blocked = way(from, to).iter().any(|(t, at)| low(*at) > height * t);
                assert!(blocked, "{from:?} is seen from {to:?} at {height}");
            }
        }
        assert!(hidden > 500, "{hidden}");
    }

    #[test]
    fn no_line_from_any_eye_reaches_a_tile_that_is_called_unseen() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let land = world(hills_with_pits);
        let tiles = tiles(&land, &sight(&land));
        let found = unseen(tiles.clone());
        let hidden = of_level(&found, 4);
        assert!(hidden.len() > 40, "{} tiles", hidden.len());
        let across = (TILES_PER_CELL * 16) as f32;
        let mut rng = Rng::new(526);
        let mut part = || rng.below(1025) as f32 / 1024.0;
        for tile in hidden {
            let number = |x: i32, y: i32| {
                let first = tiles.tile_of((0, 0));
                tiles.index((first.0 + x, first.1 + y)).unwrap()
            };
            let top = tiles.tops[&4][number(tile.0, tile.1)];
            let at = (tile.0 as f32, tile.1 as f32);
            let mut looked = 0;
            while looked < 80 {
                // every second eye is one of the nearest, which look down the steepest
                let eye = if looked % 2 == 0 {
                    (part() * across, part() * across)
                } else {
                    (at.0 - 7.0 + part() * 15.0, at.1 - 7.0 + part() * 15.0)
                };
                let (x, y) = (super::floor(eye.0), super::floor(eye.1));
                let away = (x - tile.0).abs().max((y - tile.1).abs());
                let inside = |v: f32| (0.0..across).contains(&v);
                if away < 5 || !inside(eye.0) || !inside(eye.1) {
                    continue;
                }
                looked += 1;
                let to = (at.0 + part(), at.1 + part());
                let height = tiles.eyes[number(x, y)];
                let steps = 1000;
                let blocked = (1..steps).any(|i| {
                    let t = i as f32 / steps as f32;
                    let on = |a: f32, b: f32| (a + (b - a) * t) * TILE_UNITS;
                    let ground = land.ground_height(on(to.0, eye.0), on(to.1, eye.1));
                    ground.is_some_and(|g| g > top + (height - top) * t)
                });
                assert!(blocked, "the tile at {at:?} is seen from {eye:?}");
            }
        }
    }

    #[test]
    fn land_hides_no_more_than_its_lowest_drawing_does() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let land = world(hills_with_pits);
        let fine = tiles(&land, &sight(&land));
        let mut low = fine.clone();
        let flat = Span { low: 0.0, top: 0.0 };
        // a block of another level draws a quarter of the land without its hills
        low.add((0, 0), 8, &vec![flat; 32 * 32]);
        let (fine, low) = (of_level(&unseen(fine), 4), of_level(&unseen(low), 4));
        assert!(low.len() < fine.len(), "{} of {}", low.len(), fine.len());
        assert!(!low.is_empty() && low.iter().all(|t| fine.contains(t)));
    }

    #[test]
    fn a_mesh_stays_between_the_heights_of_its_tiles_and_a_hole_in_it_hides_nothing() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let land = world(hills_with_pits);
        let block = level(16);
        let (_, mesh) = meshes(&land, &block).remove(0);
        let spans = spans_of(&mesh, 16);
        let across = 16 * TILES_PER_CELL;
        let tile = |x: f32, y: f32| {
            let of = |v: f32| usize::try_from(super::floor(v / TILE_UNITS)).unwrap();
            of(y).min(across - 1) * across + of(x).min(across - 1)
        };
        let mut rng = Rng::new(16);
        for face in faces(&mesh).filter(|f| area(f) > 1.0) {
            for _ in 0..4 {
                let (a, b) = (
                    rng.below(1000) as f32 / 999.0,
                    rng.below(1000) as f32 / 999.0,
                );
                let (a, b) = if a + b > 1.0 {
                    (1.0 - a, 1.0 - b)
                } else {
                    (a, b)
                };
                let on = |i: usize| {
                    face[0][i] + (face[1][i] - face[0][i]) * a + (face[2][i] - face[0][i]) * b
                };
                let Span { low, top } = spans[tile(on(0), on(1))];
                assert!(low - 0.5 <= on(2) && on(2) <= top + 0.5);
            }
        }
        // one face less: its tiles are open, and no other
        let middle = [0.5 * TILE_UNITS * across as f32; 2];
        let is_middle = |face: &[[f32; 3]; 3]| {
            let sides = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| {
                let side = [face[i], face[j], [middle[0] + 60.0, middle[1] + 20.0, 0.0]];
                area(&side) >= 0.0
            });
            sides == [true; 3]
        };
        let holed = spans_of(&without_faces(&mesh, is_middle).unwrap(), 16);
        let open = holed.iter().filter(|s| !s.low.is_finite()).count();
        assert!(open > 0 && open < holed.len() / 4, "{open} tiles");
        assert!(
            !holed[tile(middle[0] + 60.0, middle[1] + 20.0)]
                .low
                .is_finite()
        );
    }

    #[test]
    fn whoever_can_stand_higher_and_wherever_the_near_land_is_open_more_is_seen() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let land = world(hills_with_pits);
        let base = hidden(&land, &sight(&land));
        let fewer = |what: &str, sight: &Sight<'_>| {
            let now = hidden(&land, sight);
            assert!(
                now.len() < base.len(),
                "{what}: {} of {}",
                now.len(),
                base.len()
            );
            assert!(now.iter().all(|t| base.contains(t)), "{what}");
        };
        let higher = Sight {
            above: 6000.0,
            ..sight(&land)
        };
        fewer("a higher eye", &higher);
        let tower = |at: f32| Top {
            at: [at, at],
            radius: 300.0,
            height: 30_000.0,
        };
        let middle = CELLS as f32 * 2048.0;
        for (what, at) in [("a tower", middle), ("a tower outside", -90_000.0)] {
            let tops = [tower(at)];
            let from_top = Sight {
                tops: &tops,
                ..sight(&land)
            };
            fewer(what, &from_top);
        }
        let mut lake = land.clone();
        // a pit with water in it, in which its walls are mirrored
        lake.set_cell_water(1, 1, true, Some(2500.0));
        fewer("water", &sight(&lake));
        // a child world of one low cell: whoever is in it does not see the land of the parent beside him
        let child = Worldspace::from_cells(2, "Town", [((6, 6), CellHeights::flat(0.0))]);
        let in_town = Sight {
            children: &[&child],
            ..sight(&land)
        };
        fewer("a child world", &in_town);
        // the same land in a plugin that hides a quarter of the land of every cell in one row
        let mut made = SyntheticWorld::new(0x800, "Pits");
        for i in 0..CELLS * CELLS {
            let (x, y) = (i % CELLS, i / CELLS);
            made = made.cell(x, y, hills_with_pits(x, y));
            if y == 7 {
                made = made.hide_quarters(x, y, 0b0100);
            }
        }
        let plugin = crate::plugin::read(&world_plugin(&[], &made, false)).unwrap();
        let read = Worldspace::from_load_order(&[("Pits.esm".to_owned(), plugin)]).unwrap();
        assert!(read[0].has_hidden_land(3, 7) && !read[0].has_hidden_land(3, 6));
        fewer("hidden quarters", &sight(&read[0]));
        // flat land hides nothing
        let flat = world(|_, _| Heights::flat(800.0));
        assert_eq!(hidden(&flat, &sight(&flat)), [] as [(i32, i32); 0]);
    }

    #[test]
    fn a_cut_block_keeps_its_border_and_loses_faces_inside() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let land = world(hills_with_pits);
        let found = unseen(tiles(&land, &sight(&land)));
        let edge = 4.0 * 4096.0;
        let border = |mesh: &TerrainMesh| {
            let on = |c: &[f32; 3]| (0..2).any(|i| c[i] <= 0.0 || c[i] >= edge);
            let mut faces: Vec<_> = faces(mesh)
                .filter(|f| f.iter().any(on))
                .map(|f| f.map(|c| c.map(f32::to_bits)))
                .collect();
            faces.sort_unstable();
            faces
        };
        let mut cut = 0;
        for (cell, mesh) in meshes(&land, &level(4)) {
            let Some(less) = found.cut(&mesh, cell, 4) else {
                continue;
            };
            cut += 1;
            assert_eq!(border(&less), border(&mesh));
            // every face that is gone lies in unseen tiles alone
            let kept: Vec<_> = faces(&less).collect();
            let hidden = found.of_block(cell, 4);
            let gone: Vec<_> = faces(&mesh).filter(|f| !kept.contains(f)).collect();
            assert_eq!(gone.len(), mesh.triangle_count() - less.triangle_count());
            for (tile, _) in gone.iter().flat_map(|face| tiles_of(face, 4)) {
                let number = u32::try_from(tile.1 * 16 + tile.0).unwrap();
                assert!(
                    hidden.contains(&number),
                    "a face in the tile {tile:?} is gone"
                );
            }
        }
        assert!(cut > 0);
        // where nothing at all is seen, the faces at the border stay all the same
        let nothing = Unseen {
            hidden: BTreeMap::from([(4, vec![true; found.tiles.lows.len()])]),
            ..found
        };
        let (cell, mesh) = meshes(&land, &level(4)).remove(5);
        let less = nothing.cut(&mesh, cell, 4).unwrap();
        assert_eq!(border(&less), border(&mesh));
        assert_eq!(less.triangle_count(), border(&mesh).len());
    }

    #[test]
    fn raise_takes_the_lowest_of_only_the_tiles_a_line_can_reach() {
        let width: i32 = 20;
        let count = usize::try_from(width * width).unwrap();
        let index = |x: i32, y: i32| usize::try_from(y * width + x).unwrap();
        let mut lows = vec![0.0_f32; count];
        // A pit at side 3 of the ring, beyond where this bundle's lines come in.
        lows[index(8, 8)] = -1000.0;
        let tiles = Tiles {
            origin: (0, 0),
            width,
            height: width,
            lows,
            tops: BTreeMap::new(),
            eyes: vec![f32::NEG_INFINITY; count],
            water: vec![false; count],
            highest_eye: f32::NEG_INFINITY,
        };
        // Sector 4 goes east with `from` 0.0 and `to` 0.25; at ring 3 its lines
        // come into the ring at sides 0 and 1 only, where the land is at 0.
        let mut bundle = Bundle::new(Axis::East, 4);
        tiles.raise(&mut bundle, (5, 5), 3, 0.0);
        assert_eq!(bundle.horizon, 0.0);
    }
}
