// SPDX-License-Identifier: GPL-3.0-only

//! Which block of the far land belongs in the picture, and which ones have to be in memory for that.
//!
//! Everything here is a function of plain values and gives the same list on every machine. Which way the camera looks is no
//! value of it, so a turn changes nothing. That a block is finer the nearer it is, is a rule of this engine: how the game
//! chooses is not known.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use nvdata_lod::files::WorldFiles;
use nvdata_lod::names::{BlockId, LEVELS};

/// How much further away than the other things those are seen that are marked for it. A choice of this engine.
const HIGH: u32 = 3;

/// What a far block has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FarKind {
    /// Land.
    Land,
    /// The things that are seen from afar.
    Things,
    /// Only those of them that are seen from very far.
    HighThings,
    /// Trees.
    Trees,
}

/// One block of one kind.
pub type Key = (FarKind, BlockId);

/// A block that belongs in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chosen {
    /// What it has.
    pub kind: FarKind,
    /// Its level and its place.
    pub id: BlockId,
    /// It has cells that are near and cells that are not, so it is cut where the near ones begin.
    pub cut: bool,
}

/// A rectangle of cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cells {
    /// The one in the south-west.
    pub first: [i32; 2],
    /// The one in the north-east.
    pub last: [i32; 2],
}

/// How far everything is seen, in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    /// The land of the finest level. That of each coarser level is seen twice as far, and that of the coarsest one always.
    pub land: u32,
    /// Things. Those that are seen from very far are seen three times as far.
    pub things: u32,
    /// Trees.
    pub trees: u32,
}

/// From where and how far one sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    /// The cell from which the distances count.
    pub middle: [i32; 2],
    /// The cells that are shown as they are.
    pub near: Option<Cells>,
    /// See [`Reach`].
    pub reach: Reach,
}

/// The blocks of a worldspace. Those of trees and of things can lie on another grid than the land.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Blocks {
    /// The cell at which the grid of the land begins.
    pub corner: [i32; 2],
    /// Which blocks there are.
    pub files: WorldFiles,
}

impl View {
    /// The blocks that belong in the picture, of those that are there. Nothing is in two of them, and nothing of them lies
    /// wholly under the near cells. They are in the order of kind, level and place.
    ///
    /// A block of land gives way to the four finer ones of its square when that square is near enough and all four are there.
    /// While one of them is not, it stays, so there is no gap. Where a coarser block is not there itself, the finer ones are
    /// seen from any distance.
    #[must_use]
    pub fn choose(&self, there: &Blocks) -> Vec<Chosen> {
        let mut land = Vec::new();
        for root in there.roots() {
            self.cover(&there.files, root, &mut land);
        }
        let land = land.into_iter().map(|id| (FarKind::Land, id));
        let WorldFiles {
            things,
            high_things,
            trees,
            ..
        } = &there.files;
        let things = things.union(high_things).filter_map(|id| {
            let kind = if self.distance(*id) < self.reach.things && things.contains(id) {
                FarKind::Things
            } else {
                FarKind::HighThings
            };
            let is_seen = kind == FarKind::Things
                || (self.distance(*id) < self.high() && high_things.contains(id));
            is_seen.then_some((kind, *id))
        });
        let trees = trees
            .iter()
            .filter(|id| self.distance(**id) < self.reach.trees);
        let trees = trees.map(|id| (FarKind::Trees, *id));
        let blocks = land.chain(things).chain(trees);
        let chosen = blocks.filter_map(|(kind, id)| {
            let cut = match self.under_near(id) {
                Under::Not => false,
                Under::Partly => true,
                Under::Wholly => return None,
            };
            Some(Chosen { kind, id, cut })
        });
        let mut chosen: Vec<_> = chosen.collect();
        chosen.sort_unstable();
        chosen
    }

    /// The blocks that have to be in memory, of all that there are, the most important one first: the land from the coarsest
    /// level on, then things and trees, and of one level what is nearer. The coarser land over a finer block is among them. So
    /// something is seen at once wherever one goes, and whoever takes only the first ones has land without a gap.
    ///
    /// A square whose things are seen has its block for very far as well. So something is there while the one comes and the
    /// other goes. Blocks under the near cells are there too, because in the next moment they are not under them any more.
    #[must_use]
    pub fn needed(&self, all: &Blocks) -> Vec<Key> {
        let mut land = Vec::new();
        for root in all.roots() {
            self.descend(&all.files, root, &mut land);
        }
        let within = |blocks: &BTreeSet<BlockId>, kind: FarKind, reach: u32| -> Vec<Key> {
            let seen = blocks.iter().filter(|id| self.distance(**id) < reach);
            seen.map(|id| (kind, *id)).collect()
        };
        let files = &all.files;
        land.sort_by_cached_key(|(_, id)| (Reverse(id.level), self.distance(*id), *id));
        let mut others = within(&files.things, FarKind::Things, self.reach.things);
        others.extend(within(&files.high_things, FarKind::HighThings, self.high()));
        others.extend(within(&files.trees, FarKind::Trees, self.reach.trees));
        others.sort_by_cached_key(|(kind, id)| (self.distance(*id), *kind, *id));
        land.extend(others);
        land
    }

    /// Covers a square with land that is there, and says whether nothing of the square is missing. What lies wholly under
    /// the near cells is not missed.
    fn cover(&self, there: &WorldFiles, square: BlockId, blocks: &mut Vec<BlockId>) -> bool {
        if self.under_near(square) == Under::Wholly {
            return true;
        }
        let is_there = there.land.contains(&square);
        if !is_there || self.divides(square) {
            let before = blocks.len();
            // Every one of the four is asked, also behind one that is missing.
            let finer = square.finer().is_some_and(|finer| {
                let covered = finer.map(|one| self.cover(there, one, blocks));
                covered.into_iter().all(|covered| covered)
            });
            if finer || !is_there {
                return finer;
            }
            blocks.truncate(before);
        }
        blocks.push(square);
        true
    }

    /// Every block of land in a square down to the ones that are fine enough.
    fn descend(&self, all: &WorldFiles, square: BlockId, blocks: &mut Vec<Key>) {
        let is_there = all.land.contains(&square);
        if is_there {
            blocks.push((FarKind::Land, square));
        }
        if !is_there || self.divides(square) {
            for finer in square.finer().into_iter().flatten() {
                self.descend(all, finer, blocks);
            }
        }
    }

    /// Whether a square is so near that finer blocks belong there.
    fn divides(&self, square: BlockId) -> bool {
        // The finest level has no finer one, and the second finest gives way at the distance of the setting.
        let times = square.level / (2 * LEVELS[0]);
        self.distance(square) < self.reach.land.saturating_mul(times)
    }

    fn high(&self) -> u32 {
        self.reach.things.saturating_mul(HIGH)
    }

    /// How many cells it is to the nearest cell of a block, along the axis on which that is more.
    fn distance(&self, id: BlockId) -> u32 {
        let Cells { first, last } = Cells::of(id);
        let along = |axis: usize| {
            let middle = self.middle[axis];
            let nearest = middle.clamp(first[axis], last[axis]);
            middle.abs_diff(nearest)
        };
        along(0).max(along(1))
    }

    fn under_near(&self, id: BlockId) -> Under {
        let block = Cells::of(id);
        let Some(near) = self.near else {
            return Under::Not;
        };
        let all = |holds: fn(Cells, Cells, usize) -> bool| {
            [0, 1].into_iter().all(|axis| holds(near, block, axis))
        };
        if all(|near, block, axis| {
            near.first[axis] <= block.first[axis] && block.last[axis] <= near.last[axis]
        }) {
            Under::Wholly
        } else if all(|near, block, axis| {
            near.first[axis] <= block.last[axis] && block.first[axis] <= near.last[axis]
        }) {
            Under::Partly
        } else {
            Under::Not
        }
    }
}

/// How much of a block lies under the near cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Under {
    Not,
    Partly,
    Wholly,
}

impl Cells {
    /// Those of a block.
    #[must_use]
    pub fn of(id: BlockId) -> Self {
        let side = i32::try_from(id.level).unwrap_or(i32::MAX).max(1);
        let first = [id.x, id.y];
        Self {
            first,
            last: first.map(|cell| cell.saturating_add(side - 1)),
        }
    }

    /// Whether a cell is one of them.
    #[must_use]
    pub fn contains(self, cell: [i32; 2]) -> bool {
        [0, 1]
            .into_iter()
            .all(|axis| (self.first[axis]..=self.last[axis]).contains(&cell[axis]))
    }
}

impl Blocks {
    /// The squares of the coarsest level that have land of any level.
    fn roots(&self) -> BTreeSet<BlockId> {
        let coarsest = LEVELS[LEVELS.len() - 1];
        let land = self.files.land.iter();
        land.map(|id| BlockId::around([id.x, id.y], coarsest, self.corner))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neither number is a multiple of 4.
    const CORNER: [i32; 2] = [-49, -45];
    const SIDE: i32 = 96;

    const fn at(level: u32, x: i32, y: i32) -> BlockId {
        BlockId { level, x, y }
    }

    /// The blocks of one level that cover a world.
    fn squares(level: u32) -> impl Iterator<Item = BlockId> {
        let side = i32::try_from(level).unwrap();
        let along = move |axis: usize| (0..SIDE / side).map(move |n| CORNER[axis] + n * side);
        along(0).flat_map(move |x| along(1).map(move |y| at(level, x, y)))
    }

    /// A world with land of all levels, with things in every other block, some of them for very far, and with trees.
    fn world() -> Blocks {
        let some = |step| squares(4).step_by(step).collect();
        let files = WorldFiles {
            land: LEVELS.into_iter().flat_map(squares).collect(),
            things: some(2),
            high_things: some(6),
            trees: squares(8).collect(),
            ..WorldFiles::default()
        };
        Blocks {
            corner: CORNER,
            files,
        }
    }

    /// From this cell, with those near that are so many away.
    fn view(middle: [i32; 2], around: i32) -> View {
        View {
            middle,
            near: Some(Cells {
                first: middle.map(|cell| cell - around),
                last: middle.map(|cell| cell + around),
            }),
            reach: Reach {
                land: 8,
                things: 12,
                trees: 12,
            },
        }
    }

    /// Every cell is seen once: as a near one, or in one block of land. No block of things or trees is there twice, and
    /// none lies under the near cells.
    fn is_whole(view: &View, chosen: &[Chosen]) {
        let near = view.near.unwrap();
        let of = |kinds: &[FarKind]| -> Vec<Chosen> {
            let blocks = chosen.iter().filter(|one| kinds.contains(&one.kind));
            blocks.copied().collect()
        };
        let land = of(&[FarKind::Land]);
        let mut seen = std::collections::BTreeMap::<[i32; 2], usize>::new();
        for block in &land {
            let Cells { first, last } = Cells::of(block.id);
            let cells =
                (first[0]..=last[0]).flat_map(|x| (first[1]..=last[1]).map(move |y| [x, y]));
            let (under, over): (Vec<_>, Vec<_>) = cells.partition(|cell| near.contains(*cell));
            assert_eq!(
                (block.cut, over.is_empty()),
                (!under.is_empty(), false),
                "{block:?}"
            );
            for cell in over {
                *seen.entry(cell).or_default() += 1;
            }
        }
        for x in CORNER[0]..CORNER[0] + SIDE {
            for y in CORNER[1]..CORNER[1] + SIDE {
                let times = usize::from(!near.contains([x, y]));
                assert_eq!(
                    seen.get(&[x, y]).copied().unwrap_or(0),
                    times,
                    "{x} {y} from {view:?}"
                );
            }
        }
        for kinds in [
            &[FarKind::Things, FarKind::HighThings][..],
            &[FarKind::Trees],
        ] {
            let blocks = of(kinds);
            let ids: BTreeSet<BlockId> = blocks.iter().map(|one| one.id).collect();
            assert_eq!(ids.len(), blocks.len());
            assert!(ids.iter().all(|id| view.under_near(*id) != Under::Wholly));
        }
    }

    #[test]
    fn a_walk_has_no_gap_and_shows_nothing_twice() {
        let world = world();
        // Some fine blocks are not there yet or cannot be read. The coarsest ones are.
        let mut holes = world.clone();
        let mut number = 0_u32;
        holes.files.land.retain(|id| {
            number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            id.level == 32 || !(number >> 16).is_multiple_of(5)
        });
        assert!(holes.files.land.len() + 50 < world.files.land.len());
        for step in 0..=32 {
            for middle in [[step, 0], [-20 + step, -16 + step]] {
                for around in [0, 4] {
                    let view = view(middle, around);
                    let chosen = view.choose(&world);
                    is_whole(&view, &chosen);
                    assert!(chosen.is_sorted());
                    is_whole(&view, &view.choose(&holes));
                }
            }
        }
    }

    #[test]
    fn land_is_finer_the_nearer_it_is() {
        // The camera is in the south-west corner of the world.
        let view = view(CORNER, 1);
        let chosen = view.choose(&world());
        let level_at = |east: i32| {
            let cell = [CORNER[0] + east, CORNER[1] + 2];
            let mut land = chosen.iter().filter(|one| one.kind == FarKind::Land);
            let block = land.find(|one| Cells::of(one.id).contains(cell));
            block.map(|one| one.id.level)
        };
        assert_eq!(
            [2, 7, 15, 16, 31, 32, 63, 64, 95].map(level_at),
            [4, 4, 8, 16, 16, 32, 32, 32, 32].map(Some)
        );
        // The one block that is partly under the near cells is cut there.
        let cut: Vec<_> = chosen
            .iter()
            .filter(|one| one.cut)
            .map(|one| (one.kind, one.id.level))
            .collect();
        assert_eq!(
            cut,
            [
                (FarKind::Land, 4),
                (FarKind::Things, 4),
                (FarKind::Trees, 8)
            ]
        );
    }

    #[test]
    fn a_coarse_block_waits_for_all_four_and_gives_way_at_any_distance_when_it_is_not_there() {
        let files = |land: &[BlockId]| Blocks {
            files: WorldFiles {
                land: land.iter().copied().collect(),
                ..WorldFiles::default()
            },
            ..Blocks::default()
        };
        let ids = |view: &View, there: &Blocks| -> Vec<BlockId> {
            view.choose(there).into_iter().map(|one| one.id).collect()
        };
        let (coarse, fine) = (at(8, 0, 0), at(8, 0, 0).finer().unwrap());
        let mut near_by = view([-3, 0], 0);
        assert_eq!(
            ids(&near_by, &files(&[coarse, fine[0], fine[1], fine[2]])),
            [coarse]
        );
        assert_eq!(
            ids(&near_by, &files(&[&[coarse][..], &fine].concat())),
            [fine[0], fine[2], fine[1], fine[3]]
        );
        // One that is wholly under the near cells is not missed.
        near_by.near = Some(Cells {
            first: [-7, -4],
            last: [3, 3],
        });
        assert_eq!(
            ids(&near_by, &files(&[coarse, fine[1], fine[2], fine[3]])),
            [fine[2], fine[1], fine[3]]
        );
        let far_away = view([500, 500], 1);
        assert_eq!(
            ids(&far_away, &files(&[&[coarse][..], &fine].concat())),
            [coarse]
        );
        assert_eq!(ids(&far_away, &files(&fine[..1])), [fine[0]]);
    }

    #[test]
    fn things_and_trees_are_seen_as_far_as_the_player_says() {
        let world = world();
        let mut view = view([0, 0], 1);
        let furthest = |view: &View, kind| {
            let of_kind = view
                .choose(&world)
                .into_iter()
                .filter(|one| one.kind == kind);
            of_kind.map(|one| view.distance(one.id)).max()
        };
        for (kind, reach) in [
            (FarKind::Things, 12),
            (FarKind::HighThings, 36),
            (FarKind::Trees, 12),
        ] {
            let furthest = furthest(&view, kind).unwrap();
            assert!(
                (reach - 8..reach).contains(&furthest),
                "{kind:?}: {furthest}"
            );
        }
        // Where the block with all things is not there, the one for very far is seen.
        let mut few = world.clone();
        few.files.things.clear();
        let high = |blocks: &Blocks| {
            let high = view.choose(blocks).into_iter();
            high.filter(|one| one.kind == FarKind::HighThings).count()
        };
        assert!(high(&few) > high(&world));
        view.reach = Reach {
            land: 8,
            things: 0,
            trees: 0,
        };
        assert!(
            view.choose(&world)
                .iter()
                .all(|one| one.kind == FarKind::Land)
        );
        assert!(
            view.needed(&world)
                .iter()
                .all(|(kind, _)| *kind == FarKind::Land)
        );
    }

    #[test]
    fn what_is_needed_has_the_coarse_land_first_and_everything_that_is_chosen() {
        let world = world();
        let here = view([0, 0], 4);
        let needed = here.needed(&world);
        let set: BTreeSet<Key> = needed.iter().copied().collect();
        assert_eq!(set.len(), needed.len());
        let chosen = here.choose(&world);
        assert!(chosen.iter().all(|one| set.contains(&(one.kind, one.id))));
        // What is under the near cells is needed in the next moment.
        assert!(set.contains(&(FarKind::Land, BlockId::around([0, 0], 4, CORNER))));
        let land = needed
            .iter()
            .take_while(|(kind, _)| *kind == FarKind::Land)
            .count();
        assert!(needed[..land].is_sorted_by_key(|(_, id)| Reverse(id.level)));
        assert!(
            needed[land..]
                .iter()
                .all(|(kind, _)| *kind != FarKind::Land)
        );
        // So with a part of it only, the land is whole all the same.
        for some in [9, 20, 60, land] {
            let mut there = Blocks {
                corner: CORNER,
                ..Blocks::default()
            };
            there.files.land = needed[..some].iter().map(|(_, id)| *id).collect();
            is_whole(&here, &here.choose(&there));
        }
        // Everything ends somewhere, also at the end of the numbers.
        let end = view([i32::MAX, i32::MIN], 0);
        assert_eq!(end.choose(&world).len(), 9);
    }
}
