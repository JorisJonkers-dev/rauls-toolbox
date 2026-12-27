// SPDX-License-Identifier: GPL-3.0-only

//! Which cells are near the camera, and what stands in them.
//!
//! This is a rule of this engine about what it shows. The simulation knows nothing of it, and it says nothing about how
//! the game chooses.

use std::cmp::Reverse;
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
        "Draw distance",
        "How far you see the ground and the things on it, in cells of 59 metres in each \
         direction. More cells need a faster computer.",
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
}

/// The cells that are shown.
///
/// A cell is there from the moment in which it is at most so many cells away as [`CELLS_AROUND`] says, and it goes when it
/// is two cells further away than that. So a camera that goes back and forth over a border makes nothing come and go. When
/// the setting changes, it counts at once and to the cell.
///
/// In a worldspace they are always a rectangle without a hole, because the far land begins where they end. So the rows and the
/// columns come and go as a whole, and a corner can be there one cell earlier than its own distance says.
///
/// New cells come one after another, the nearest first, because each of them takes time. Until the last one is there, the far
/// land stays where they are missing: [`whole_from`](Self::whole_from). What stands in the cells that go is taken away one cell
/// after another too, for the same reason: [`leaves`](Self::leaves).
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Near {
    /// Where the camera was, and how far it saw.
    seen_from: Option<(Spot, u32)>,
    /// The rectangle from the spot at its south-west corner to the one at its north-east corner.
    corners: Option<[Spot; 2]>,
    /// Those of it that are shown.
    spots: BTreeSet<Spot>,
    /// Those of it that are still to come, the next one last.
    coming: Vec<Spot>,
    /// Those that are not shown any more, but nobody has taken away yet what is there.
    going: Vec<Spot>,
    /// Every spot of this rectangle is shown.
    whole: Option<[Spot; 2]>,
}

/// The part of the first rectangle that lies in the second one too.
fn both([a, b]: [Spot; 2], [c, d]: [Spot; 2]) -> Option<[Spot; 2]> {
    let first = [0, 1].map(|axis| a.grid[axis].max(c.grid[axis]));
    let last = [0, 1].map(|axis| b.grid[axis].min(d.grid[axis]));
    let is_there = a.space == c.space && first[0] <= last[0] && first[1] <= last[1];
    is_there.then(|| [first, last].map(|grid| Spot { grid, ..a }))
}

/// In which order the cells come: those beside the camera, then those in front of it, then those behind it, and of each the
/// nearest first.
fn order(spot: Spot, camera: Spot, [east, north]: [f32; 2]) -> (bool, i64) {
    let away = [0, 1].map(|axis| i64::from(spot.grid[axis]) - i64::from(camera.grid[axis]));
    #[expect(
        clippy::cast_precision_loss,
        reason = "only whether it is in front counts"
    )]
    let ahead = away[0] as f32 * east + away[1] as f32 * north;
    let is_beside = away.iter().all(|away| away.abs() <= 1);
    let far = away.map(|away| away.saturating_mul(away));
    (!is_beside && ahead < 0.0, far[0].saturating_add(far[1]))
}

impl Near {
    /// Goes to where the camera is, which looks along this way, to the east and to the north. What is too far away is not
    /// shown any more, and [`take`](Self::take) gives what is still to come. Returns whether anything is other than before.
    pub fn follow(&mut self, camera: Option<Spot>, around: u32, looks: [f32; 2]) -> bool {
        let seen_from = camera.map(|spot| (spot, around));
        if self.seen_from == seen_from {
            return false;
        }
        self.whole = self.whole_from(camera, around);
        self.corners = self.corners_from(camera, around);
        self.seen_from = seen_from;
        let (Some([first, last]), Some(camera)) = (self.corners, camera) else {
            self.going.extend(std::mem::take(&mut self.spots));
            self.coming.clear();
            return true;
        };
        let along = |axis: usize| first.grid[axis]..=last.grid[axis];
        let goes = self.spots.extract_if(.., |spot| {
            let is_in = |axis: usize| along(axis).contains(&spot.grid[axis]);
            spot.space != first.space || !is_in(0) || !is_in(1)
        });
        self.going.extend(goes);
        let spots = along(1).flat_map(|y| along(0).map(move |x| [x, y]));
        let spots = spots.map(|grid| Spot { grid, ..first });
        self.coming = spots.filter(|spot| !self.spots.contains(spot)).collect();
        self.coming
            .sort_by_cached_key(|spot| Reverse((order(*spot, camera, looks), *spot)));
        self.settles();
        true
    }

    /// The spot that comes next. It is shown from now on.
    pub fn take(&mut self) -> Option<Spot> {
        let spot = self.coming.pop()?;
        // It is there again before anybody took it away.
        self.going.retain(|going| *going != spot);
        self.spots.insert(spot);
        self.settles();
        Some(spot)
    }

    /// A spot that is not shown any more, for whoever takes away what is there. Each is given once.
    pub fn leaves(&mut self) -> Option<Spot> {
        self.going.pop()
    }

    /// How many spots are still to come.
    #[must_use]
    pub const fn coming(&self) -> usize {
        self.coming.len()
    }

    fn settles(&mut self) {
        if self.coming.is_empty() {
            self.whole = self.corners;
        }
    }

    /// The spots at the south-west and at the north-east corner of the rectangle that is shown when all of it has come.
    #[must_use]
    pub const fn corners(&self) -> Option<[Spot; 2]> {
        self.corners
    }

    /// The corners of a rectangle in which every spot is shown, and stays when [`follow`](Self::follow) goes to this camera.
    /// Where it ends, the far land has to begin.
    #[must_use]
    pub fn whole_from(&self, camera: Option<Spot>, around: u32) -> Option<[Spot; 2]> {
        both(self.whole?, self.corners_from(camera, around)?)
    }

    /// The same corners as they will be when [`follow`](Self::follow) has gone to this camera, for whoever has to know it earlier in
    /// a frame.
    #[must_use]
    pub fn corners_from(&self, camera: Option<Spot>, around: u32) -> Option<[Spot; 2]> {
        let camera = camera?;
        let before = self.seen_from.map(|(_, around)| around);
        let room = i32::from(before == Some(around));
        let around = match camera.space {
            Space::World(_) => i32::try_from(around).unwrap_or(i32::MAX),
            Space::Inside(_) => 0,
        };
        let wanted = camera
            .grid
            .map(|middle| [middle.saturating_sub(around), middle.saturating_add(around)]);
        // What is there and not too far away stays: along both axes, or it is not one rectangle any more.
        let there = self
            .corners()
            .filter(|[first, _]| first.space == camera.space);
        let kept = there.map(|[first, last]| {
            [0, 1].map(|axis| {
                let [from, to] = wanted[axis];
                let from = first.grid[axis].max(from.saturating_sub(room));
                [from, last.grid[axis].min(to.saturating_add(room))]
            })
        });
        let kept = kept.filter(|kept| kept.iter().all(|[from, to]| from <= to));
        let kept = kept.unwrap_or(wanted);
        let sides = [0, 1].map(|axis| {
            let ([from, to], [first, last]) = (wanted[axis], kept[axis]);
            [from.min(first), to.max(last)]
        });
        Some([0, 1].map(|end| Spot {
            grid: sides.map(|side| side[end]),
            ..camera
        }))
    }

    /// Whether what is there is shown by now. Something of which nobody says where it is, is always shown: it is better seen in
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

    /// The camera goes there and everything comes. Returns what came, in the order of the spots.
    fn goes(near: &mut Near, camera: Option<Spot>, around: u32) -> Option<Vec<Spot>> {
        let is_new = near.follow(camera, around, [0.0, 1.0]);
        let mut came: Vec<_> = std::iter::from_fn(|| near.take()).collect();
        came.sort_unstable();
        is_new.then_some(came)
    }

    fn inside(cell: u32) -> Spot {
        let (space, grid) = (Space::Inside(id(cell)), [0, 0]);
        Spot { space, grid }
    }

    #[test]
    fn a_camera_on_a_border_makes_nothing_come_and_go() {
        let mut near = Near::default();
        assert_eq!(goes(&mut near, Some(world(0, 0)), 1).unwrap().len(), 9);
        assert_eq!(goes(&mut near, Some(world(0, 0)), 1), None);
        let new = goes(&mut near, Some(world(1, 0)), 1).unwrap();
        assert_eq!(new, [world(2, -1), world(2, 0), world(2, 1)]);
        assert!(near.shows(Some(world(-1, 0))));
        for x in [0, 1, 0, 1] {
            assert_eq!(goes(&mut near, Some(world(x, 0)), 1), Some(Vec::new()));
        }
        assert_eq!(near.spots().len(), 12);
        // One cell further on, the last column is too far away.
        goes(&mut near, Some(world(2, 0)), 1).unwrap();
        assert!(!near.shows(Some(world(-1, 0))) && near.shows(Some(world(0, 0))));
    }

    #[test]
    fn what_is_near_stays_a_rectangle_round_a_corner_and_after_a_jump() {
        let mut near = Near::default();
        goes(&mut near, Some(world(0, 0)), 1).unwrap();
        goes(&mut near, Some(world(1, 0)), 1).unwrap();
        // The column in the west is still there, so the new row in the north has it too.
        let new = goes(&mut near, Some(world(1, 1)), 1).unwrap();
        assert_eq!(new, [-1, 0, 1, 2].map(|x| world(x, 2)));
        assert_eq!(near.corners(), Some([world(-1, -1), world(2, 2)]));
        assert_eq!(near.spots().len(), 16);
        // After a jump along one axis nothing is kept along the other one either.
        goes(&mut near, Some(world(1, 9)), 1).unwrap();
        assert_eq!(near.corners(), Some([world(0, 8), world(2, 10)]));
        assert_eq!(near.spots().len(), 9);
        // Wherever one walks, there is no hole.
        let steps = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]];
        let mut at = [1, 9];
        for step in steps.iter().cycle().take(40) {
            at = [at[0] + step[0], at[1] + step[1]];
            let camera = Some(world(at[0], at[1]));
            let told = near.corners_from(camera, 2);
            goes(&mut near, camera, 2).unwrap();
            assert_eq!([near.corners(), near.corners_from(camera, 2)], [told; 2]);
            let [first, last] = near.corners().unwrap().map(|spot| spot.grid);
            let sides = [0, 1].map(|axis| last[axis].abs_diff(first[axis]) as usize + 1);
            assert_eq!(near.spots().len(), sides[0] * sides[1]);
            assert!(sides.iter().all(|side| (5..=6).contains(side)));
        }
    }

    #[test]
    fn cells_come_one_after_another_and_the_far_land_waits_for_the_last() {
        let mut near = Near::default();
        // The camera looks to the east.
        assert!(near.follow(Some(world(0, 0)), 2, [1.0, 0.0]));
        assert_eq!((near.coming(), near.spots().len()), (25, 0));
        let came: Vec<_> = (0..25).map(|_| near.take().unwrap()).collect();
        assert_eq!(came[0], world(0, 0));
        let far = |spot: &Spot| spot.grid.map(i32::abs).into_iter().max();
        assert!(came[..9].iter().all(|spot| far(spot) <= Some(1)));
        let mut next = came[9..12].to_vec();
        next.sort_unstable();
        assert_eq!(next, [world(0, -2), world(0, 2), world(2, 0)]);
        // Those behind the camera come last: the five in the west, and the two beside them in each corner.
        assert!(
            came[..18]
                .iter()
                .all(|spot| spot.grid[0] >= 0 || far(spot) == Some(1))
        );
        assert!(came[18..].iter().all(|spot| spot.grid[0] < 0));
        assert_eq!((near.take(), near.coming()), (None, 0));

        // A new column in the east. As long as one of it is missing, only the cells that were there before are a whole.
        let (camera, all) = (Some(world(1, 0)), Some([world(-2, -2), world(3, 2)]));
        let before = Some([world(-2, -2), world(2, 2)]);
        assert_eq!(near.whole_from(camera, 2), before);
        assert!(near.follow(camera, 2, [1.0, 0.0]));
        assert_eq!(near.coming(), 5);
        for left in (0..5).rev() {
            assert_eq!((near.whole_from(camera, 2), near.corners()), (before, all));
            let spot = near.take().unwrap();
            assert!(near.shows(Some(spot)) && spot.grid[0] == 3);
            assert_eq!(near.coming(), left);
        }
        assert_eq!(near.whole_from(camera, 2), all);

        // What goes is no part of it from the same moment on, and what did not come in time does not come any more.
        assert!(near.follow(Some(world(3, 0)), 2, [1.0, 0.0]));
        near.take();
        let camera = Some(world(5, 0));
        let stays = Some([world(2, -2), world(3, 2)]);
        assert_eq!(near.whole_from(camera, 2), stays);
        assert!(near.follow(camera, 2, [1.0, 0.0]));
        assert_eq!(near.whole_from(camera, 2), stays);
        assert_eq!(near.spots().len() + near.coming(), 30);

        // After a jump nothing is there, so the far land is everywhere.
        near.follow(Some(world(90, 0)), 2, [1.0, 0.0]);
        near.take();
        assert_eq!(near.whole_from(Some(world(90, 0)), 2), None);
        near.follow(Some(inside(3)), 2, [1.0, 0.0]);
        assert_eq!(near.whole_from(Some(inside(3)), 2), None);
        near.take();
        assert_eq!(near.whole_from(Some(inside(3)), 2), Some([inside(3); 2]));
    }

    #[test]
    fn what_goes_is_given_once_and_not_at_all_when_it_comes_back_before() {
        let mut near = Near::default();
        goes(&mut near, Some(world(0, 0)), 1).unwrap();
        assert_eq!(near.leaves(), None);
        // A column goes, and all is there at the end that was there before it.
        goes(&mut near, Some(world(2, 0)), 1).unwrap();
        let first = near.leaves().unwrap();
        assert!(first.grid[0] == -1 && !near.shows(Some(first)));
        goes(&mut near, Some(world(0, 0)), 1).unwrap();
        let left: Vec<_> = std::iter::from_fn(|| near.leaves()).collect();
        assert_eq!(left.len(), 3);
        assert!(left.iter().all(|spot| spot.grid[0] == 3), "{left:?}");
        goes(&mut near, None, 1).unwrap();
        assert_eq!(std::iter::from_fn(|| near.leaves()).count(), 12);
    }

    #[test]
    fn an_inner_cell_shows_itself_and_a_worldspace_only_its_own() {
        let mut near = Near::default();
        assert!(near.shows(None) && !near.shows(Some(world(0, 0))));
        goes(&mut near, Some(world(0, 0)), 2).unwrap();
        assert_eq!(goes(&mut near, Some(inside(3)), 2), Some(vec![inside(3)]));
        assert_eq!(near.spots().collect::<Vec<_>>(), [inside(3)]);
        assert!(!near.shows(Some(inside(4))) && near.shows(None));
        assert_eq!(goes(&mut near, None, 2), Some(Vec::new()));
        assert_eq!(near.spots().len(), 0);
    }

    #[test]
    fn another_distance_counts_at_once() {
        let mut near = Near::default();
        goes(&mut near, Some(world(0, 0)), 3).unwrap();
        goes(&mut near, Some(world(0, 0)), 1).unwrap();
        assert_eq!(near.spots().len(), 9);
        assert_eq!(goes(&mut near, Some(world(0, 0)), 3).unwrap().len(), 40);
        // The end of the numbers is no end of the program.
        goes(&mut near, Some(world(i32::MAX, i32::MIN)), 1).unwrap();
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
