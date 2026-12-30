// SPDX-License-Identifier: GPL-3.0-only

//! [`Walls`]: where the light of a lamp ends, and the floor that it falls on.

use std::collections::BTreeSet;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_ai::{Grounds, Spot};
use nvsim_physics::{CellKey, Kind, Sight, Small, Solids};
use nvsim_world::Space;

use crate::Simulation;
use crate::ground::{are_same, room_of};
use crate::models::Models;

/// What light does not go through in the cell of a place and in those around it.
///
/// It exists for whoever draws the light of a lamp. It is as things were when it was asked for, cheap to clone, and another thread can
/// ask it.
#[derive(Debug, Clone, Default)]
pub struct Walls {
    solids: Vec<Arc<Solids>>,
    /// Where people can walk, and the space to ask it for.
    paths: Option<(Arc<Grounds>, Space)>,
}

/// Models of things around a place that nobody has read yet. Whoever wants to know what is there lets another thread read them first,
/// because a file that is opened in a frame makes the frame late.
#[derive(Debug, Clone)]
pub struct UnreadModels {
    models: Arc<Models>,
    paths: BTreeSet<Arc<str>>,
}

impl UnreadModels {
    /// The files, by their paths in the game.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.paths.iter().map(AsRef::as_ref)
    }

    /// Reads them, and does nothing for one that somebody has read since.
    pub fn read(&self) {
        self.paths().for_each(|path| self.models.warm(path));
    }
}

/// A place on a floor where people walk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// X, Y and Z, in units of a plugin file.
    pub at: [f32; 3],
    /// How much of the floor it stands for, in square units.
    pub area: f32,
}

/// How much floor a place stands for at most, in square units: about two square metres, a choice of this engine. So no lamp falls
/// between two places.
const LARGE: f32 = 10_000.0;
/// A piece of floor is cut into so many parts along each side at most.
const PARTS: u8 = 64;

/// What holds a lamp is not in its way: things of less than two metres that come nearer than 30 centimetres, in units of a plugin
/// file. Both are choices of this engine.
const HOLDER: Small = Small {
    side: 140.0,
    near: 21.0,
};

/// Light goes into the solid shape of a wall and of a ceiling, by so many units: half a metre, and one and a half. A window lies
/// deeper than that shape, and above a flat shape are the beams of a ceiling and what is between them. Both are choices of this engine.
const INTO_A_WALL: f32 = 35.0;
const INTO_A_CEILING: f32 = 105.0;
/// What is less than two metres along two of its sides is no wall and no ceiling.
const WALL: f32 = 140.0;

impl Walls {
    /// How far something is in a direction whose length is 1, and how far light comes that way. That is a little farther where a wall
    /// or a ceiling is, and never out on its other side. Nothing when nothing is in reach.
    #[must_use]
    pub fn light(sight: &Sight<'_>, way: [f32; 3]) -> Option<[f32; 2]> {
        sight.light(way, |second, [.., up]| match up {
            _ if second < WALL => 0.0,
            ..-0.7 => INTO_A_CEILING,
            0.7.. => 0.0,
            _ => INTO_A_WALL,
        })
    }

    /// How far the light of a lamp at this place goes in every direction, at most `reach`. The lamp itself can be a thing with
    /// shapes, and they are not in its way.
    #[must_use]
    pub fn sight(&self, lamp: FormId, at: [f32; 3], reach: f32) -> Sight<'_> {
        let counts = |thing, kind| thing != lamp && stops_light(kind);
        Sight::from(at, reach, &self.solids, HOLDER, counts)
    }

    /// The floor on which people walk around this place, as far as `reach` along X and Y, and some more of it. A place where nobody
    /// can walk has none.
    pub fn floor(&self, at: [f32; 3], reach: f32) -> impl Iterator<Item = Floor> {
        let here = self.paths.iter().flat_map(move |(paths, space)| {
            let spot = Spot { space: *space, at };
            paths.around(spot, f64::from(reach))
        });
        #[expect(clippy::cast_possible_truncation, reason = "the nearest is wanted")]
        let stored = |corners: [[f64; 3]; 3]| corners.map(|corner| corner.map(|axis| axis as f32));
        here.map(stored).flat_map(places)
    }
}

/// The places of a triangle of the floor: the middles of equal parts that are not [`LARGE`].
fn places([first, second, third]: [[f32; 3]; 3]) -> impl Iterator<Item = Floor> {
    let sides = [second, third].map(|to| [0, 1, 2].map(|axis| to[axis] - first[axis]));
    let [one, other] = sides;
    // As seen from above, because light on a floor falls from above.
    let area = (one[0] * other[1] - one[1] * other[0]).abs() / 2.0;
    let parts = (1..PARTS).find(|parts| area <= LARGE * f32::from(*parts).powi(2));
    let parts = parts.unwrap_or(PARTS);
    let side = f32::from(parts);
    let area = area / side.powi(2);
    // Between two parts that look like the whole one is one that is turned by half a turn.
    let rows = (0..parts).flat_map(move |row| (0..parts - row).map(move |column| (row, column)));
    let middles = rows.flat_map(move |(row, column)| {
        let middle = |thirds: u8| {
            let along = |number: u8| (f32::from(number) + f32::from(thirds) / 3.0) / side;
            (along(row), along(column))
        };
        let is_between = row + column + 1 < parts;
        [Some(middle(1)), is_between.then(|| middle(2))]
    });
    middles.flatten().map(move |(along, across)| Floor {
        at: [0, 1, 2].map(|axis| first[axis] + one[axis] * along + other[axis] * across),
        area,
    })
}

/// Two are equal when nothing was put there, taken away or moved between them. The floor never changes.
impl PartialEq for Walls {
    fn eq(&self, other: &Self) -> bool {
        are_same(&self.solids, &other.solids)
    }
}

/// Whether light ends on such a shape. The numbers are the layers of claim C7 of `specs/nif/solid-shapes.md`: what never moves or only
/// by an animation, trees, props, terrain and ground, and what has no layer. Glass, water, fences that one looks through, what can be
/// pushed or carried, people, and walls that nobody sees let light through. Which of them do is a choice of this engine.
fn stops_light(kind: Kind) -> bool {
    let is_dense = |layer: u8| matches!(layer, 0 | 1 | 2 | 9 | 10 | 13 | 17);
    is_dense(kind.body.layer) && kind.shape.is_none_or(|shape| is_dense(shape.layer))
}

impl Simulation {
    /// What stops light around a place now, whether the world rests or not.
    ///
    /// Near a player nearly all of it is there already, because the tick needed it. Elsewhere it is made here. A door that holds
    /// nobody, because it is only a way through a wall, is among it: nothing opens one yet, so it is drawn shut.
    ///
    /// # Errors
    ///
    /// This opens no file. When there are models that nobody has read yet, it gives those instead, and one asks again when they are
    /// read. One that could not be read counts as read, and nothing of it is solid.
    pub fn walls_around(&self, space: Space, place: [f32; 3]) -> Result<Walls, UnreadModels> {
        let paths = Some((Arc::clone(&self.paths), space));
        let (space, room) = room_of(space);
        let Some(cell) = CellKey::at(space, room, place) else {
            return Ok(Walls::default());
        };
        let world = self.sim.world();
        self.ground.look(world);
        let cells = cell.with_neighbours();
        let unread: BTreeSet<_> = cells
            .flat_map(|cell| self.ground.unread(world, cell))
            .collect();
        if !unread.is_empty() {
            let models = Arc::clone(self.ground.models());
            return Err(UnreadModels {
                models,
                paths: unread,
            });
        }
        let mut all = self.ground.around(world, cell);
        let doors = all.iter().map(|solids| solids.cell());
        let doors: Vec<_> = doors
            .filter_map(|cell| self.ground.doors(world, cell))
            .collect();
        all.extend(doors);
        Ok(Walls { solids: all, paths })
    }
}
