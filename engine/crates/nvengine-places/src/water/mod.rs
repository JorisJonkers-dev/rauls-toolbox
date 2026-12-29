// SPDX-License-Identifier: GPL-3.0-only

//! The water of the cells near the camera, and the water far away.
//!
//! [`nvsim_world::water`] says where water is and of which kind, and [`nvsim_scenery::water`] how a kind looks. Here both become
//! [`Place::waters`], in the axes and the units of the scene. It draws nothing.
//!
//! | File | Holds |
//! | --- | --- |
//! | [`area`] | Rectangles of cells: which are new in one, and few of them for a whole lake |
//! | `look.rs` | The look of a kind in the units of the scene |
//!
//! Whoever draws can count on this:
//!
//! - All water is level rectangles of whole cells. Cells beside each other with the same water are one of them, near by and far away,
//!   because each is drawn by itself. It has the id of its first cell. Equal looks are one and the same value.
//! - A room has no border in its record, so its water is a square of cells around the camera. Its walls hide the rest.
//! - Water that lies below all land of its cell is left out, because nobody can see it. Most cells of a desert have some, and a
//!   mirror image would be made for it.
//! - The far water is all other water of the worldspace. No two sheets lie over each other. The original has one sheet at one height
//!   under the whole world instead. That would need the far land over it, and a lake that stands higher would end where the near
//!   cells do.
//!
//! All cells are looked at once, when a game starts. A frame in which the camera stays in its cell looks at none, and one in which
//! it goes to the next cell at those that are new.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

pub mod area;
mod look;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::math::{Rect, Vec3Swizzles};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, RunningGame, Stage};
use nvengine_render::place::{Shared, WaterId, WaterLook, WaterState, WaterSurface};
use nvengine_render::{CameraState, CellId, Place};
use nvengine_settings::Settings;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvengine_world::{CELLS_AROUND, CameraSpace, CameraSystems, Cells, Near, Spot};
use nvsim_core::Forms;
use nvsim_scenery::water::WaterForm;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::water::{Water, cells_with_water, far_water_of_cell, water_of_cell};
use nvsim_world::{CellPlace, Ground, Space};

use area::{Squares, merged};

/// The side of a cell in units of a plugin.
const CELL: f32 = Ground::STEP * 32.0;
/// The water of a room goes on for so many cells around that of the camera.
const AROUND_IN_ROOM: i32 = 8;
/// Nobody looks at a cell that is so many away from the middle of its worldspace. A damaged record can say any number.
const FURTHEST: u32 = 4096;

/// The water that is in the scene, and what is known of the game for it.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Waters {
    /// The cells that have water, by their place. It is made when a game starts.
    cells: HashMap<CellPlace, FormId>,
    /// The water of each worldspace as it is from afar. It is made then too.
    from_afar: HashMap<FormId, Vec<(Squares, Water)>>,
    /// What was near in the last frame.
    seen: Option<Seen>,
    /// The water of the near cells that have some, by their number to the north and then to the east.
    near: BTreeMap<[i32; 2], Water>,
    /// Which water is in the scene, and over which cells.
    shown: BTreeMap<WaterId, Squares>,
    looks: Looks,
}

/// The looks of the kinds that were seen.
#[derive(Debug, Default)]
struct Looks(HashMap<KindAndWaves, Shared<WaterLook>>);

/// A kind of water and the picture of its waves.
type KindAndWaves = (Option<FormId>, Option<Arc<str>>);

/// What is near the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seen {
    space: Space,
    squares: Squares,
}

/// Where the camera is, and what is near it.
#[derive(SystemParam)]
struct Eye<'w> {
    space: Res<'w, CameraSpace>,
    camera: Res<'w, CameraState>,
    near: Res<'w, Near>,
    settings: Res<'w, Settings>,
}

impl Eye<'_> {
    /// The cells that are near in this frame. The scene moves the ground there after this.
    fn seen(&self) -> Option<Seen> {
        let (space, at) = (self.space.0?, to_plugin(self.camera.place));
        let squares = if let Space::World(_) = space {
            let around = u32::try_from(self.settings.get(CELLS_AROUND)).unwrap_or(0);
            let spot = Spot::of(space, at);
            let [first, last] = self.near.corners_from(spot, around)?;
            Squares {
                first: first.grid,
                last: last.grid,
            }
        } else {
            Squares::around(CellForm::grid_at(at)?, AROUND_IN_ROOM)
        };
        Some(Seen { space, squares })
    }
}

impl Waters {
    /// Learns which cells of this game have water. What is in the scene is of the game before.
    fn begin(&mut self, game: Option<&RunningGame>, land: &Cells, place: &mut Place) {
        self.leave(place);
        *self = Self::default();
        let Some(game) = game else {
            return;
        };
        let forms = game.world().stores().forms();
        self.cells = cells_with_water(forms).collect();
        let mut worlds: HashMap<FormId, BTreeMap<[i32; 2], Water>> = HashMap::new();
        for (cell, id) in &self.cells {
            let CellPlace::Grid(world, grid) = *cell else {
                continue;
            };
            let space = Space::World(world);
            // Without a land nobody knows whether some of the water is over it.
            let is_there = grid.iter().all(|number| number.unsigned_abs() < FURTHEST);
            let ground = land.land(Spot { space, grid }).filter(|_| is_there);
            let water = ground.and_then(|(_, land)| {
                far_water_of_cell(forms, *id).filter(|water| reaches(water, &land.ground))
            });
            if let Some(water) = water {
                let [x, y] = grid;
                worlds.entry(world).or_default().insert([y, x], water);
            }
        }
        let worlds = worlds.into_iter();
        self.from_afar = worlds
            .map(|(world, cells)| (world, merged(cells)))
            .collect();
    }

    /// Takes everything out of the scene.
    fn leave(&mut self, place: &mut Place) {
        for water in std::mem::take(&mut self.shown).into_keys() {
            place.waters.remove(&water);
        }
        self.near.clear();
        self.seen = None;
    }

    /// Brings the scene from what was near to what is near now.
    fn go(&mut self, to: Seen, forms: Forms<'_>, land: &Cells, place: &mut Place) {
        let before = self.seen.filter(|seen| seen.space == to.space);
        if before.is_none() {
            self.leave(place);
        }
        self.seen = Some(to);
        let mut now = BTreeMap::new();
        match to.space {
            Space::World(world) => {
                self.near.retain(|[y, x], _| to.squares.has([*x, *y]));
                for [x, y] in to.squares.without(before.map(|seen| seen.squares)) {
                    if let Some(water) = self.water_at(world, [x, y], forms, land) {
                        self.near.insert([y, x], water);
                    }
                }
                now.extend(self.near_by(world));
                now.extend(self.far_away(world, to.squares));
            }
            Space::Inside(cell) => {
                let water = water_of_cell(forms, cell);
                now.extend(water.map(|water| (WaterId::Cell(CellId(cell)), (to.squares, water))));
            }
        }
        self.put(now, forms, place);
    }

    /// The water of a near cell, when some of it is over the land. The water far away serves a cell whose own lies under
    /// its land, because the near square cuts that cell out of every far sheet: without it no water would be over it.
    fn water_at(
        &self,
        world: FormId,
        grid: [i32; 2],
        forms: Forms<'_>,
        land: &Cells,
    ) -> Option<Water> {
        let cell = *self.cells.get(&CellPlace::Grid(world, grid))?;
        let space = Space::World(world);
        let ground = land.land(Spot { space, grid });
        let is_over =
            |water: &Water| ground.is_none_or(|(_, land)| reaches(water, &land.ground));
        let over_land =
            |water: &Water| matches!(ground, Some((_, land)) if reaches(water, &land.ground));
        let water = water_of_cell(forms, cell).filter(is_over);
        water.or_else(|| far_water_of_cell(forms, cell).filter(over_land))
    }

    /// The water of the near cells in few pieces, each with the name of its first cell.
    fn near_by(&self, world: FormId) -> impl Iterator<Item = (WaterId, (Squares, Water))> {
        let pieces = merged(self.near.clone()).into_iter();
        pieces.filter_map(move |(piece, water)| {
            let first = *self.cells.get(&CellPlace::Grid(world, piece.first))?;
            Some((WaterId::Cell(CellId(first)), (piece, water)))
        })
    }

    /// All water of the worldspace that is not near, named in the same way.
    fn far_away(
        &self,
        world: FormId,
        near: Squares,
    ) -> impl Iterator<Item = (WaterId, (Squares, Water))> {
        let whole = self.from_afar.get(&world).into_iter().flatten();
        let pieces = whole.flat_map(move |(squares, water)| {
            let pieces = squares.beside(near);
            pieces.map(move |piece| (piece, water.clone()))
        });
        pieces.filter_map(move |(piece, water)| {
            let first = *self.cells.get(&CellPlace::Grid(world, piece.first))?;
            Some((WaterId::Far(first), (piece, water)))
        })
    }

    /// Puts this water into the scene in the place of what is there. A piece that stays as it was is left alone.
    fn put(
        &mut self,
        mut now: BTreeMap<WaterId, (Squares, Water)>,
        forms: Forms<'_>,
        place: &mut Place,
    ) {
        self.shown.retain(|id, squares| {
            let stays = now.get(id).is_some_and(|(piece, _)| piece == squares);
            if stays {
                now.remove(id);
            } else {
                place.waters.remove(id);
            }
            stays
        });
        for (id, (piece, water)) in now {
            let state = self.looks.state(&water, piece, forms);
            place.waters.insert(id, state);
            self.shown.insert(id, piece);
        }
    }
}

impl Looks {
    /// This water over these squares.
    fn state(&mut self, water: &Water, over: Squares, forms: Forms<'_>) -> WaterState {
        let form = water.kind.and_then(|kind| forms.get::<WaterForm>(kind));
        let noise = water.noise(form.and_then(|form| form.noise.as_ref()));
        let look = self.0.entry((water.kind, noise.clone()));
        let look = look.or_insert_with(|| {
            let plain = WaterForm::default();
            Shared(look::look(form.unwrap_or(&plain), noise).into())
        });
        WaterState {
            surface: WaterSurface::Level {
                height: look::metres(water.height),
                area: square(over),
            },
            look: look.clone(),
        }
    }
}

/// Whether some of the water is over the land.
fn reaches(water: &Water, land: &Ground) -> bool {
    let heights = land.heights().as_slice();
    heights.iter().any(|height| *height < water.height)
}

/// These squares in the axes and the unit of the engine: x to the east and y to the south.
fn square(squares: Squares) -> Rect {
    #[expect(clippy::cast_precision_loss, reason = "a cell has a small number")]
    let corner = |[x, y]: [i32; 2]| to_bevy([x as f32 * CELL, y as f32 * CELL, 0.0]).xz();
    let end = squares.last.map(|cell| cell.saturating_add(1));
    Rect::from_corners(corner(squares.first), corner(end))
}

/// Writes the water that is near now and was not in the last frame, and takes out what is not near any more.
fn show(
    eye: Eye<'_>,
    game: Option<Res<'_, RunningGame>>,
    rows: Res<'_, Deltas<ReferenceRow>>,
    land: Res<'_, Cells>,
    mut waters: ResMut<'_, Waters>,
    mut place: ResMut<'_, Place>,
) {
    // Whoever follows a game starts anew in the frame in which it starts, and after a load.
    if rows.start.is_some() {
        waters.begin(game.as_deref(), &land, &mut place);
    }
    let seen = eye.seen().filter(|_| game.is_some());
    if waters.seen == seen {
        return;
    }
    match game.zip(seen) {
        Some((game, seen)) => {
            waters.go(seen, game.world().stores().forms(), &land, &mut place);
        }
        None => waters.leave(&mut place),
    }
}

/// Whether the app has a scene in which something can be shown.
fn has_scene(near: Option<Res<'_, Near>>, place: Option<Res<'_, Place>>) -> bool {
    near.is_some() && place.is_some()
}

/// Adds the systems of the water. The build calls it.
pub fn register(app: &mut App) {
    app.init_resource::<Waters>().add_systems(
        Update,
        show.run_if(has_scene)
            .run_if(resource_exists::<Cells>)
            .after(Stage::Mirror)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
