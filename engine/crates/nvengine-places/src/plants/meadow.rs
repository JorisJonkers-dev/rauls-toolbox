// SPDX-License-Identifier: GPL-3.0-only

//! The grass of the cells that are near enough.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use nvdata_resolve::FormId;
use nvengine_render::place::{GrassId, GrassState, TuftState};
use nvengine_render::{CellId, Place};
use nvengine_world::axes::{direction_to_bevy, to_bevy};
use nvengine_world::{Cells, Spot};
use nvsim_core::Forms;
use nvsim_scenery::plants::{Grasses, Soil, Tuft, grow};
use nvsim_world::Space;
use nvsim_world::water::water_of_cell;

/// The side of a cell, in the unit of a plugin.
const CELL: f32 = 4096.0;
/// So many metres before the grass of a cell can be seen, it grows.
const BEFORE: f32 = 12.0;
/// So many metres after nothing of it is seen any more, it goes. So a camera that goes back and forth makes none grow twice.
const AFTER: f32 = 40.0;
/// So many cells grow at one time.
const AT_ONCE: usize = 6;
/// The part of a second in which the wave of a grass counts. No page says it, so it is a `[hypothesis]`. The 45 grasses of both games
/// have 10 to 100 `[observed]` (counted over the records on 2026-12-27), and with seconds a meadow would nearly stand still.
const WAVE: f32 = 0.1;
/// The shortest and the longest time in which a tuft sways to and fro, in seconds. A record can state any number.
const PERIODS: [f32; 2] = [0.4, 60.0];

/// What the player wants.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wanted {
    /// How far grass is seen, in metres.
    pub distance: f32,
    /// How much of what the files say.
    pub density: f32,
}

impl Wanted {
    fn is_nothing(self) -> bool {
        self.distance <= 0.0 || self.density <= 0.0
    }
}

/// The grass of one cell.
type Grown = Vec<(GrassId, GrassState)>;

/// The grass around the camera.
#[derive(Debug, Default)]
pub struct Meadow {
    /// What the plugins say. A thread that grows some has it too.
    grasses: Arc<Grasses>,
    density: f32,
    growing: BTreeMap<Spot, Task<Grown>>,
    /// The cells that are done, each with the grass that it has in the scene.
    grown: BTreeMap<Spot, Vec<GrassId>>,
    /// Some cell is near enough and not begun yet.
    is_behind: bool,
}

impl Meadow {
    pub fn is_settled(&self) -> bool {
        !self.is_behind && self.growing.is_empty()
    }

    /// Everything goes, and so does what is growing.
    pub fn clear(&mut self, place: &mut Place) {
        self.growing.clear();
        for id in std::mem::take(&mut self.grown).into_values().flatten() {
            place.grasses.remove(&id);
        }
        self.is_behind = false;
    }

    /// Reads the records of a game.
    pub fn start(&mut self, forms: Forms<'_>) {
        let grasses = Grasses::of(forms);
        for (texture, grass) in grasses.missing() {
            tracing::warn!(
                %texture,
                %grass,
                "a texture of the land names a grass that is not there or that is damaged"
            );
        }
        self.grasses = grasses.into();
    }

    /// Lets grass come and go with the camera, which is at `from`: east and south.
    pub fn follow(
        &mut self,
        from: Option<(Space, Vec2)>,
        wanted: Wanted,
        cells: &Cells,
        forms: Option<Forms<'_>>,
        place: &mut Place,
    ) {
        let (Some((space, from)), Some(forms), false) = (from, forms, wanted.is_nothing()) else {
            self.clear(place);
            return;
        };
        if self.density.to_bits() != wanted.density.to_bits() {
            self.clear(place);
            self.density = wanted.density;
        }
        let away = |spot: &Spot| {
            let area = area(spot.grid);
            (area.half_size() - (from - area.center()).abs())
                .min(Vec2::ZERO)
                .length()
        };
        let stays = |spot: &Spot| spot.space == space && away(spot) <= wanted.distance + AFTER;
        self.growing.retain(|spot, _| stays(spot));
        for (_, gone) in self.grown.extract_if(.., |spot, _| !stays(spot)) {
            for id in gone {
                place.grasses.remove(&id);
            }
        }
        let done = self.growing.extract_if(.., |_, task| task.is_finished());
        for (spot, task) in done {
            let grown = block_on(task);
            let ids = grown.iter().map(|(id, _)| *id).collect();
            self.grown.insert(spot, ids);
            place.grasses.extend(grown);
        }

        let mut near: Vec<(f32, Spot)> = around(space, from, wanted.distance + BEFORE)
            .map(|spot| (away(&spot), spot))
            .filter(|(away, spot)| {
                *away <= wanted.distance + BEFORE
                    && !self.grown.contains_key(spot)
                    && !self.growing.contains_key(spot)
            })
            .collect();
        near.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.1.cmp(&other.1)));
        let room = AT_ONCE.saturating_sub(self.growing.len());
        self.is_behind = near.len() > room;
        for (_, spot) in near.into_iter().take(room) {
            let Some((cell, land)) = cells.land(spot) else {
                self.grown.insert(spot, Vec::new());
                continue;
            };
            let (grasses, density) = (Arc::clone(&self.grasses), wanted.density);
            let ground = Arc::clone(&land.ground);
            let water = water_of_cell(forms, cell).map(|water| water.height);
            // The pool is there when Bevy's own plugin made it, and made here otherwise.
            let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
            let task = pool.spawn(async move {
                let soil = Soil {
                    ground: &ground,
                    grid: spot.grid,
                    water,
                };
                let grown = grow(&grasses, soil, density).into_iter();
                let states = grown.filter_map(|(kind, tufts)| {
                    let cell = CellId(cell);
                    Some((GrassId { cell, kind }, state(&grasses, kind, &tufts)?))
                });
                states.collect()
            });
            self.growing.insert(spot, task);
        }
    }
}

/// The cells of which some part can be so near.
fn around(space: Space, from: Vec2, reach: f32) -> impl Iterator<Item = Spot> {
    let side = to_bevy([CELL, 0.0, 0.0]).x;
    #[expect(clippy::cast_possible_truncation, reason = "a grid has small numbers")]
    let cell = |at: f32| (at / side).floor() as i32;
    let [west, east] = [from.x - reach, from.x + reach].map(cell);
    // A place counts to the south, and the grid to the north.
    let [south, north] = [-from.y - reach, -from.y + reach].map(cell);
    let rows = south..=north;
    rows.flat_map(move |y| (west..=east).map(move |x| [x, y]))
        .map(move |grid| Spot { space, grid })
}

/// Where a cell is: east and south.
fn area(grid: [i32; 2]) -> Rect {
    #[expect(clippy::cast_precision_loss, reason = "a grid has small numbers")]
    let corner = |[x, y]: [i32; 2]| {
        let at = to_bevy([x as f32 * CELL, y as f32 * CELL, 0.0]);
        Vec2::new(at.x, at.z)
    };
    Rect::from_corners(corner(grid), corner(grid.map(|at| at.saturating_add(1))))
}

/// All tufts of one grass in a cell, for the scene. A grass without a model is not seen.
fn state(grasses: &Grasses, kind: FormId, tufts: &[Tuft]) -> Option<GrassState> {
    let form = grasses.kind(kind)?;
    let tufts: Vec<TuftState> = tufts.iter().map(tuft).collect();
    let [least, most] = PERIODS;
    Some(GrassState {
        model: Arc::clone(form.model.as_ref()?),
        // Without a period it does not sway.
        period: if form.wave_period > 0.0 {
            (form.wave_period * WAVE).clamp(least, most)
        } else {
            0.0
        },
        tufts: tufts.into(),
    })
}

fn tuft(tuft: &Tuft) -> TuftState {
    let up = direction_to_bevy(tuft.up);
    let turned = Quat::from_rotation_y(tuft.turn * std::f32::consts::TAU);
    let [red, green, blue] = tuft.ground;
    let ground = LinearRgba::from(Srgba::rgb(red, green, blue));
    TuftState {
        place: to_bevy(tuft.place),
        rotation: Quat::from_rotation_arc(Vec3::Y, up) * turned,
        width: tuft.width,
        height: tuft.height,
        colour: ground.to_vec3() * tuft.light,
    }
}
