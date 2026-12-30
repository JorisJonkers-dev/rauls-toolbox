// SPDX-License-Identifier: GPL-3.0-only
//! Which files of far land each worldspace has, from the names of all files of a game.
//!
//! What is there follows from the names and not from the settings of the worldspace. No page says what the game does when the
//! two disagree, and a mod can bring blocks and leave the settings as they were. So the settings only say where the grid begins,
//! and only when no other grid has more blocks.

use std::collections::{BTreeMap, BTreeSet};

use crate::names::{BlockId, FarFile, LEVELS, parse};
use crate::settings::LodSettings;

impl BlockId {
    /// The four blocks of the next finer level that cover the same square: the two in the south first, and of two the one in
    /// the west. There is none finer than the finest level.
    #[must_use]
    pub fn finer(self) -> Option<[Self; 4]> {
        let level = self.level / 2;
        if level < LEVELS[0] {
            return None;
        }
        let half = i32::try_from(level).ok()?;
        let at = |east, north| Self {
            level,
            x: self.x.saturating_add(east),
            y: self.y.saturating_add(north),
        };
        Some([at(0, 0), at(half, 0), at(0, half), at(half, half)])
    }

    /// The block of `level` that has the cell, on the grid that begins at `corner`.
    #[must_use]
    pub fn around(cell: [i32; 2], level: u32, corner: [i32; 2]) -> Self {
        let side = i32::try_from(level).unwrap_or(i32::MAX).max(1);
        let along = |cell: i32, corner: i32| {
            let begins = corner.rem_euclid(side);
            cell.saturating_sub(cell.wrapping_sub(begins).rem_euclid(side))
        };
        Self {
            level,
            x: along(cell[0], corner[0]),
            y: along(cell[1], corner[1]),
        }
    }

    /// Whether the block is one of the grid that begins at `corner`.
    #[must_use]
    pub fn is_on(self, corner: [i32; 2]) -> bool {
        Self::around([self.x, self.y], self.level, corner) == self
    }

    /// Whether a cell can have such a number: the settings of a worldspace have 16 bits for it.
    fn is_in_reach(self) -> bool {
        [self.x, self.y]
            .into_iter()
            .all(|n| i16::try_from(n).is_ok())
    }
}

/// The files of far land of every worldspace that has some, by the name of the worldspace in lower case.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FarFiles(BTreeMap<String, WorldFiles>);

impl FarFiles {
    /// Finds them among the paths of all files of a game. Those are lower case with forward slashes, as `nvdata-vfs` gives
    /// them, and each is there once: which copy of a file wins is not asked here.
    #[must_use]
    pub fn among<'a>(paths: impl IntoIterator<Item = &'a str>) -> Self {
        let mut worlds = BTreeMap::<String, WorldFiles>::new();
        for (world, file) in paths.into_iter().filter_map(parse) {
            if !worlds.contains_key(world) {
                worlds.insert(world.to_owned(), WorldFiles::default());
            }
            if let Some(files) = worlds.get_mut(world) {
                files.add(file);
            }
        }
        Self(worlds)
    }

    /// Those of a worldspace, by its editor id in any case.
    #[must_use]
    pub fn of(&self, world: &str) -> Option<&WorldFiles> {
        self.0.get(&world.to_ascii_lowercase())
    }

    /// Every worldspace with its files, in the order of the names.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &WorldFiles)> {
        self.0.iter().map(|(name, files)| (name.as_str(), files))
    }
}

/// The files of far land of one worldspace.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorldFiles {
    /// Whether it has settings.
    pub settings: bool,
    /// Whether it has a list of the kinds of far trees.
    pub tree_kinds: bool,
    /// The blocks of land with a model.
    pub land: BTreeSet<BlockId>,
    /// The blocks of land with a picture of their colours.
    pub colours: BTreeSet<BlockId>,
    /// The blocks of land with a picture of their directions.
    pub normals: BTreeSet<BlockId>,
    /// The blocks of far things.
    pub things: BTreeSet<BlockId>,
    /// The blocks with those things only that are marked to be seen from very far.
    pub high_things: BTreeSet<BlockId>,
    /// The blocks with a list of far trees.
    pub trees: BTreeSet<BlockId>,
}

impl WorldFiles {
    fn add(&mut self, file: FarFile) {
        let (blocks, id) = match file {
            FarFile::Settings => return self.settings = true,
            FarFile::TreeKinds => return self.tree_kinds = true,
            FarFile::Land(id) => (&mut self.land, id),
            FarFile::Colours(id) => (&mut self.colours, id),
            FarFile::Normals(id) => (&mut self.normals, id),
            FarFile::Things(id) => (&mut self.things, id),
            FarFile::HighThings(id) => (&mut self.high_things, id),
            FarFile::Trees(id) => (&mut self.trees, id),
        };
        blocks.insert(id);
    }

    /// Whether there is anything to see: a worldspace can have settings alone.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let Self {
            land,
            things,
            high_things,
            trees,
            ..
        } = self;
        [land, things, high_things, trees]
            .into_iter()
            .all(BTreeSet::is_empty)
    }

    /// The cell at which the grid of the blocks of land and of things begins. They begin at one cell and repeat with their
    /// own side (row `game-lod-block-grid`). When two tools with two grids made files for a worldspace, the grid counts whose
    /// blocks cover the most cells, all levels together: so neither one old block nor many small ones decide. Of two that are
    /// equal it is that of the settings, and then the one that begins nearer to zero, so that it is the same on every machine.
    ///
    /// The lists of trees have no say, because they can have a grid of their own. Things can have one too, and there is mostly
    /// far less of them than of the land (see [`Self::take_strays`]).
    #[must_use]
    pub fn corner(&self, settings: Option<&LodSettings>) -> [i32; 2] {
        // A square with things that are seen from very far has them in its other block too, so the two are one voice.
        let things = self.things.union(&self.high_things);
        let own = settings.map(|settings| {
            let (x, y) = settings.south_west;
            [i32::from(x), i32::from(y)]
        });
        corner_of(self.land.iter().chain(things), own)
    }

    /// Takes out what lies on another grid than the one that begins at `corner`, and gives it back. Such a block covers a part
    /// of two others, so with it something would be seen twice. That happens when two tools with two grids made files for one
    /// worldspace.
    ///
    /// The lists of trees are held against their own grid, and that is the one of the others only when no other has more of
    /// them: in some worldspaces of Fallout 3 all lists begin at other cells than the land (`[observed]`, "Grids" in the README).
    ///
    /// Things of which none is on the grid of the land have a grid of their own too. When one is, the others are taken out,
    /// however many they are: Tale of Two Wastelands has the same things on two grids, and more of them on the wrong one.
    pub fn take_strays(&mut self, corner: [i32; 2]) -> Vec<FarFile> {
        type File = fn(BlockId) -> FarFile;
        let of_trees = corner_of(self.trees.iter(), Some(corner));
        let things = || self.things.union(&self.high_things);
        let of_things = if things().any(|id| id.is_in_reach() && id.is_on(corner)) {
            corner
        } else {
            corner_of(things(), Some(corner))
        };
        let mut strays = Vec::new();
        let mut take = |blocks: &mut BTreeSet<BlockId>, corner, file: File| {
            blocks.retain(|id| {
                let fits = id.is_in_reach() && id.is_on(corner);
                if !fits {
                    strays.push(file(*id));
                }
                fits
            });
        };
        take(&mut self.land, corner, FarFile::Land);
        take(&mut self.colours, corner, FarFile::Colours);
        take(&mut self.normals, corner, FarFile::Normals);
        take(&mut self.things, of_things, FarFile::Things);
        take(&mut self.high_things, of_things, FarFile::HighThings);
        take(&mut self.trees, of_trees, FarFile::Trees);
        strays
    }
}

/// The cell at which the grid begins whose blocks cover the most cells. Of two that are equal it is `own`, and then the one
/// that begins nearer to zero.
fn corner_of<'a>(blocks: impl Iterator<Item = &'a BlockId>, own: Option<[i32; 2]>) -> [i32; 2] {
    fn grid(cell: [i32; 2], level: u32) -> [i32; 2] {
        let side = i32::try_from(level).unwrap_or(i32::MAX).max(1);
        cell.map(|along| along.rem_euclid(side))
    }
    let mut covered = BTreeMap::<(u32, [i32; 2]), u64>::new();
    let mut begins = BTreeMap::<[i32; 2], [i32; 2]>::new();
    // One that is out of reach is taken out in any case, so it has no say.
    for id in blocks.filter(|id| id.is_in_reach()) {
        let cell = [id.x, id.y];
        *covered.entry((id.level, grid(cell, id.level))).or_default() += u64::from(id.level).pow(2);
        begins.entry(grid(cell, LEVELS[3])).or_insert(cell);
    }
    let cells = |corner: [i32; 2]| -> u64 {
        let on = LEVELS.map(|level| covered.get(&(level, grid(corner, level))));
        on.into_iter().flatten().sum()
    };
    let mut all = own.into_iter().chain(begins.into_values());
    let first = all.next().unwrap_or_default();
    let most = all.fold((cells(first), first), |most, corner| {
        let cells = cells(corner);
        if cells > most.0 {
            (cells, corner)
        } else {
            most
        }
    });
    most.1
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn at(level: u32, x: i32, y: i32) -> BlockId {
        BlockId { level, x, y }
    }

    fn settings(south_west: (i16, i16)) -> LodSettings {
        LodSettings::for_bounds(south_west, (63, 63), 32)
    }

    fn world(files: &[FarFile]) -> WorldFiles {
        let paths: Vec<String> = files.iter().map(|file| file.path("W").unwrap()).collect();
        let all = FarFiles::among(paths.iter().map(String::as_str));
        all.of("w").cloned().unwrap_or_default()
    }

    #[test]
    fn each_worldspace_has_its_own_files_and_nothing_else_is_one() {
        let land = at(8, -8, 0);
        let mut paths: Vec<String> = [
            FarFile::Land(land),
            FarFile::Colours(land),
            FarFile::HighThings(at(4, 0, 4)),
            FarFile::TreeKinds,
        ]
        .map(|file| file.path("Mojave").unwrap())
        .into();
        paths.push(FarFile::Settings.path("Zion").unwrap());
        paths.push("meshes/made/up.nif".to_owned());
        let files = FarFiles::among(paths.iter().map(String::as_str));
        let names: Vec<_> = files.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["mojave", "zion"]);
        let expected = WorldFiles {
            tree_kinds: true,
            land: [land].into(),
            colours: [land].into(),
            high_things: [at(4, 0, 4)].into(),
            ..WorldFiles::default()
        };
        assert_eq!(files.of("MOJAVE"), Some(&expected));
        assert!(!expected.is_empty() && files.of("zion").unwrap().is_empty());
        assert_eq!(files.of("vault"), None);
    }

    #[test]
    fn four_finer_blocks_cover_the_square_of_a_coarser_one() {
        let four = at(16, -6, 10).finer().unwrap();
        assert_eq!(
            four,
            [at(8, -6, 10), at(8, 2, 10), at(8, -6, 18), at(8, 2, 18)]
        );
        for finer in four {
            assert_eq!(
                BlockId::around([finer.x + 7, finer.y + 7], 16, [-6, 10]),
                at(16, -6, 10)
            );
        }
        assert_eq!(at(4, 0, 0).finer(), None);
    }

    #[test]
    fn a_grid_that_begins_at_an_odd_cell_is_followed_on_both_sides_of_zero() {
        let corner = [-7, 5];
        for level in [4, 8, 16, 32] {
            for cell in [[-100, -100], [-7, 5], [-8, 4], [0, 0], [99, 31]] {
                let id = BlockId::around(cell, level, corner);
                let side = i32::try_from(level).unwrap();
                assert!(id.x <= cell[0] && cell[0] < id.x + side, "{cell:?} {id:?}");
                assert!(id.y <= cell[1] && cell[1] < id.y + side, "{cell:?} {id:?}");
                assert!(id.is_on(corner) && !id.is_on([corner[0] + 1, corner[1]]));
            }
        }
        // The ends of the numbers are no end of the program.
        for cell in [[i32::MIN; 2], [i32::MAX; 2]] {
            for corner in [[i32::MIN; 2], [i32::MAX; 2]] {
                let _ = BlockId::around(cell, 32, corner).finer();
            }
        }
    }

    #[test]
    fn the_blocks_say_where_the_grid_begins_and_the_settings_only_when_they_fit() {
        let odd = [at(32, -5, 3), at(32, 27, 3), at(4, -5, 3)].map(FarFile::Land);
        let world_of = |more: &[FarFile]| world(&[&odd[..], more].concat());
        // -37 and -29 are on the same grid of 32.
        assert_eq!(
            world_of(&[]).corner(Some(&settings((-37, -29)))),
            [-37, -29]
        );
        assert_eq!(world_of(&[]).corner(Some(&settings((-64, -64)))), [-5, 3]);
        assert_eq!(world_of(&[]).corner(None), [-5, 3]);
        // One block of another tool does not move it.
        let stray = FarFile::Land(at(32, -64, -64));
        assert_eq!(world_of(&[stray]).corner(None), [-5, 3]);
        // Neither does one that lies on the grid of settings that somebody left as they were.
        let left = Some(settings((-64, -64)));
        assert_eq!(world_of(&[stray]).corner(left.as_ref()), [-5, 3]);
        // Nor one of the coarsest level that is alone among many finer ones, nor many small ones among whole levels.
        let finer: Vec<_> = (0..20).map(|x| FarFile::Land(at(8, x * 8, 0))).collect();
        let alone = [&finer[..], &[FarFile::Land(at(32, 1, 1))]].concat();
        assert_eq!(world(&alone).corner(None), [0, 0]);
        let small: Vec<_> = (0..100)
            .map(|x| FarFile::Land(at(4, x * 4 + 1, 2)))
            .collect();
        assert_eq!(world_of(&small).corner(None), [-5, 3]);
        assert_eq!(
            world(&[FarFile::Settings]).corner(Some(&settings((-9, 1)))),
            [-9, 1]
        );
        // What is in the blocks does not matter: on the grid of 8 is no place for -1 when land begins at 3.
        let finer_land = [FarFile::Land(at(4, 3, 3)), FarFile::Land(at(8, -1, 7))];
        assert_eq!(world(&finer_land).corner(None), [-1, 7]);
        // Blocks at cells that no worldspace has move nothing, however many they are.
        let nowhere = [40_005, 40_037, 40_069].map(|x| FarFile::Land(at(32, x, 5)));
        assert_eq!(world_of(&nowhere).corner(None), [-5, 3]);
        // Three squares of things are 48 cells and not 96, also when each has a second block for very far.
        let both = (0..3).flat_map(|x| {
            let id = at(4, x * 4, 0);
            [FarFile::Things(id), FarFile::HighThings(id)]
        });
        let land = std::iter::once(FarFile::Land(at(8, 1, 1)));
        let files: Vec<_> = both.chain(land).collect();
        assert_eq!(world(&files).corner(None), [1, 1]);
    }

    #[test]
    fn what_lies_on_another_grid_is_taken_out_and_named() {
        let far = FarFile::Things(at(4, 40_000, 0));
        let mut world = world(&[
            FarFile::Land(at(8, 0, 0)),
            FarFile::Land(at(8, 4, 0)),
            FarFile::Things(at(4, 4, 0)),
            FarFile::Trees(at(8, 0, 0)),
            FarFile::Trees(at(8, 2, 0)),
            far,
        ]);
        let corner = world.corner(None);
        assert_eq!(corner, [0, 0]);
        let strays = world.take_strays(corner);
        let expected = [FarFile::Land(at(8, 4, 0)), far, FarFile::Trees(at(8, 2, 0))];
        assert_eq!(strays, expected);
        assert_eq!(world.land, [at(8, 0, 0)].into());
        assert_eq!(world.things, [at(4, 4, 0)].into());
        // Of two grids with one list each it is that of the land.
        assert_eq!(world.trees, [at(8, 0, 0)].into());
    }

    #[test]
    fn things_of_which_none_is_on_the_grid_of_the_land_have_their_own() {
        let land = [at(16, 4, 7), at(4, 4, -25)].map(FarFile::Land);
        let beside = [at(4, 3, -25), at(4, 7, -25), at(4, -1, 3)];
        let high = FarFile::HighThings(at(4, 7, -25));
        let files = [&land[..], &beside.map(FarFile::Things), &[high]].concat();
        let mut alone = world(&files);
        let corner = alone.corner(None);
        assert!(at(16, 4, 7).is_on(corner) && !beside[0].is_on(corner));
        assert_eq!(alone.take_strays(corner), []);
        assert_eq!(alone.things, beside.into());
        assert_eq!(alone.high_things, [at(4, 7, -25)].into());
        // One of another tool that lies on neither would be seen twice.
        let stray = FarFile::Things(at(4, 5, -25));
        let mut mixed = world(&[&files[..], &[stray]].concat());
        assert_eq!(mixed.take_strays(corner), [stray]);
        // As soon as one is on the grid of the land the same things are there twice, and those beside it go. It counts as one
        // also when it is for very far alone, and not when no worldspace has such a cell.
        let nowhere = FarFile::Things(at(4, 40_000, -25));
        let mut lost = world(&[&files[..], &[nowhere]].concat());
        assert_eq!(lost.take_strays(corner), [nowhere]);
        let fits = at(4, 8, -25);
        let mut twice = world(&[&files[..], &[FarFile::HighThings(fits)]].concat());
        assert_eq!(twice.take_strays(corner).len(), 4);
        assert!(twice.things.is_empty() && twice.high_things == [fits].into());
    }

    #[test]
    fn the_lists_of_trees_have_a_grid_of_their_own() {
        let trees = [at(8, 3, 1), at(8, 11, 1), at(8, -5, 9)];
        let land = at(16, 0, 0);
        let files = [&trees.map(FarFile::Trees)[..], &[FarFile::Land(land)]].concat();
        let mut alone = world(&files);
        let corner = alone.corner(None);
        // Many lists do not move the land, and the land takes none of them out.
        assert_eq!(corner, [0, 0]);
        assert_eq!(alone.take_strays(corner), []);
        assert_eq!((alone.trees, alone.land), (trees.into(), [land].into()));
        // One list of another tool would show trees twice, also when it lies on the grid of the land.
        let stray = FarFile::Trees(at(8, 8, 0));
        let mut mixed = world(&[&files[..], &[stray]].concat());
        assert_eq!(mixed.take_strays(corner), [stray]);
        assert_eq!(mixed.trees, trees.into());
        // Where nothing else is, they say themselves where they begin.
        let mut only = world(&trees.map(FarFile::Trees));
        assert_eq!(only.take_strays(only.corner(None)), []);
    }
}
