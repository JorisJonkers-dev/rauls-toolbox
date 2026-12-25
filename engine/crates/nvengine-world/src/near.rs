// SPDX-License-Identifier: GPL-3.0-only

//! Which cells are near the camera, and what stands in them.
//!
//! This is a rule of this engine about what it shows. The simulation knows nothing of it, and it says nothing about how
//! the game chooses.

use std::collections::{BTreeSet, HashMap};
use std::fmt;

use bevy::ecs::resource::Resource;
use nvdata_resolve::FormId;
use nvengine_settings::{SettingDef, SettingKey};
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;

/// How many cells of a worldspace are shown around the one in which the camera is, in each direction.
pub const CELLS_AROUND: SettingKey<i64> = SettingKey::new("world.cells-around");

/// The setting of this file. The default is a choice of this engine.
pub(crate) fn defs() -> [SettingDef; 1] {
    [SettingDef::number(
        CELLS_AROUND,
        "Cells around you",
        "How far you see the ground and the things on it: so many cells in each direction, and one is \
         59 metres wide. More cells need a faster computer.",
        1..=16,
        4,
    )]
}

/// In which worldspace or inner cell the camera is. Its place is no answer to that, because every worldspace and every
/// inner cell counts its positions from its own zero. At first nobody says it, and then nothing is shown but what has no
/// space either.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
// state: presentation
pub struct CameraSpace(pub Option<Space>);

/// One place on the grid of a worldspace, or a whole inner cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Spot {
    /// The worldspace or the inner cell.
    pub space: Space,
    /// The place on the grid, to the east and to the north. It is 0 and 0 in an inner cell, which has no grid.
    pub grid: [i32; 2],
}

impl Spot {
    /// Where something with this position is. Nothing when the position is too far away for any grid.
    #[must_use]
    pub fn of(space: Space, position: [f32; 3]) -> Option<Self> {
        let grid = match space {
            Space::World(_) => CellForm::grid_at(position)?,
            Space::Inside(_) => [0, 0],
        };
        Some(Self { space, grid })
    }

    /// How many cells it is from another one of the same worldspace, along the axis on which that is more.
    fn from(self, other: Self) -> u32 {
        let along = |axis: usize| self.grid[axis].abs_diff(other.grid[axis]);
        along(0).max(along(1))
    }
}

/// The cells that are shown.
///
/// A cell is there from the moment in which it is at most so many cells away as [`CELLS_AROUND`] says, and it goes when it
/// is two cells further away than that. So a camera that goes back and forth over a border makes nothing come and go. When
/// the setting changes, it counts at once and to the cell.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Near {
    /// Where the camera was, and how far it saw.
    seen_from: Option<(Spot, u32)>,
    spots: BTreeSet<Spot>,
}

impl Near {
    /// Goes to where the camera is. Returns the spots that were not there before, and nothing when all is as it was.
    pub fn follow(&mut self, camera: Option<Spot>, around: u32) -> Option<Vec<Spot>> {
        let seen_from = camera.map(|spot| (spot, around));
        if self.seen_from == seen_from {
            return None;
        }
        let before = self.seen_from.map(|(_, around)| around);
        let room = u32::from(before == Some(around));
        self.seen_from = seen_from;
        let Some(camera) = camera else {
            self.spots.clear();
            return Some(Vec::new());
        };
        self.spots
            .retain(|spot| spot.space == camera.space && spot.from(camera) <= around + room);
        let around = match camera.space {
            Space::World(_) => i32::try_from(around).unwrap_or(i32::MAX),
            Space::Inside(_) => 0,
        };
        let along = |axis: usize| {
            let middle = camera.grid[axis];
            middle.saturating_sub(around)..=middle.saturating_add(around)
        };
        let spots = along(1).flat_map(|y| along(0).map(move |x| [x, y]));
        let spots = spots.map(|grid| Spot { grid, ..camera });
        Some(spots.filter(|spot| self.spots.insert(*spot)).collect())
    }

    /// Whether what is there is shown. Something of which nobody says where it is, is always shown: it is better seen in
    /// the wrong place than missing. That is what was made in play, until a command says where it makes it.
    #[must_use]
    pub fn shows(&self, spot: Option<Spot>) -> bool {
        spot.is_none_or(|spot| self.spots.contains(&spot))
    }

    /// Every spot that is shown, in one order on every machine.
    pub fn spots(&self) -> impl ExactSizeIterator<Item = Spot> {
        self.spots.iter().copied()
    }
}

/// What is at each spot, so that a cell that comes near needs a look at its own things only.
#[derive(Default)]
pub struct Things {
    spots: HashMap<FormId, Spot>,
    at: HashMap<Spot, BTreeSet<FormId>>,
}

impl fmt::Debug for Things {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (things, spots) = (self.spots.len(), self.at.len());
        write!(f, "Things({things} at {spots} spots)")
    }
}

impl Things {
    /// Something is there now, or nobody says where it is.
    pub fn put(&mut self, id: FormId, spot: Option<Spot>) {
        let before = match spot {
            Some(spot) => self.spots.insert(id, spot),
            None => self.spots.remove(&id),
        };
        if before == spot {
            return;
        }
        if let Some(before) = before
            && let Some(at) = self.at.get_mut(&before)
        {
            at.remove(&id);
            if at.is_empty() {
                self.at.remove(&before);
            }
        }
        if let Some(spot) = spot {
            self.at.entry(spot).or_default().insert(id);
        }
    }

    /// Where something is, when somebody said so.
    #[must_use]
    pub fn spot(&self, id: FormId) -> Option<Spot> {
        self.spots.get(&id).copied()
    }

    /// Everything at a spot, in the order of the ids.
    pub fn at(&self, spot: Spot) -> impl Iterator<Item = FormId> {
        self.at.get(&spot).into_iter().flatten().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    fn world(x: i32, y: i32) -> Spot {
        let space = Space::World(id(1));
        Spot {
            space,
            grid: [x, y],
        }
    }

    fn inside(cell: u32) -> Spot {
        let (space, grid) = (Space::Inside(id(cell)), [0, 0]);
        Spot { space, grid }
    }

    #[test]
    fn a_camera_on_a_border_makes_nothing_come_and_go() {
        let mut near = Near::default();
        assert_eq!(near.follow(Some(world(0, 0)), 1).unwrap().len(), 9);
        assert_eq!(near.follow(Some(world(0, 0)), 1), None);
        let new = near.follow(Some(world(1, 0)), 1).unwrap();
        assert_eq!(new, [world(2, -1), world(2, 0), world(2, 1)]);
        assert!(near.shows(Some(world(-1, 0))));
        for x in [0, 1, 0, 1] {
            assert_eq!(near.follow(Some(world(x, 0)), 1), Some(Vec::new()));
        }
        assert_eq!(near.spots().len(), 12);
        // One cell further on, the last column is too far away.
        near.follow(Some(world(2, 0)), 1).unwrap();
        assert!(!near.shows(Some(world(-1, 0))) && near.shows(Some(world(0, 0))));
    }

    #[test]
    fn an_inner_cell_shows_itself_and_a_worldspace_only_its_own() {
        let mut near = Near::default();
        assert!(near.shows(None) && !near.shows(Some(world(0, 0))));
        near.follow(Some(world(0, 0)), 2).unwrap();
        assert_eq!(near.follow(Some(inside(3)), 2), Some(vec![inside(3)]));
        assert_eq!(near.spots().collect::<Vec<_>>(), [inside(3)]);
        assert!(!near.shows(Some(inside(4))) && near.shows(None));
        assert_eq!(near.follow(None, 2), Some(Vec::new()));
        assert_eq!(near.spots().len(), 0);
    }

    #[test]
    fn another_distance_counts_at_once() {
        let mut near = Near::default();
        near.follow(Some(world(0, 0)), 3).unwrap();
        near.follow(Some(world(0, 0)), 1).unwrap();
        assert_eq!(near.spots().len(), 9);
        assert_eq!(near.follow(Some(world(0, 0)), 3).unwrap().len(), 40);
        // The end of the numbers is no end of the program.
        near.follow(Some(world(i32::MAX, i32::MIN)), 1).unwrap();
        assert_eq!(near.spots().len(), 4);
    }

    #[test]
    fn things_are_found_at_their_spot_and_nowhere_else() {
        let mut things = Things::default();
        things.put(id(5), Some(world(0, 0)));
        things.put(id(4), Some(world(0, 0)));
        things.put(id(6), None);
        let at = |things: &Things, spot| things.at(spot).collect::<Vec<_>>();
        assert_eq!(at(&things, world(0, 0)), [id(4), id(5)]);
        things.put(id(4), Some(world(1, 0)));
        assert_eq!(at(&things, world(0, 0)), [id(5)]);
        assert_eq!(things.spot(id(4)), Some(world(1, 0)));
        things.put(id(4), None);
        assert_eq!(
            (things.spot(id(4)), at(&things, world(1, 0))),
            (None, vec![])
        );
        assert_eq!(things.at.len(), 1);
    }
}
