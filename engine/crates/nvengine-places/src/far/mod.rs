// SPDX-License-Identifier: GPL-3.0-only

//! The far land: the blocks of land, things and trees that are seen beyond the cells near the camera.
//!
//! They are files of the player's installation, which `nvdata-lod` reads. `nvsim-scenery` says of which worldspace they are.
//! Which block belongs in the picture is [`View::choose`](choose::View::choose), a function of plain values. This module
//! follows the camera, keeps the blocks in memory that are needed from there, and writes four fields of [`Place`]:
//! `far_land`, `far_things`, `far_trees` and `near`. It draws nothing: that is what `nvengine-wgpu-far` does.
//!
//! Whoever draws can count on this:
//!
//! - A block in the scene is loaded, with its pictures. [`AssetLoader`] gives the same assets for the same paths at once.
//! - The place of a block is zero, because its file has its place in the worldspace.
//! - No two blocks of land have a cell in common, and no two of things. Together with the near cells the land has no gap.
//! - A block of land can reach under the near cells, and so can the things of a block, which stand over the edge of its
//!   square as well. Both are cut along `near`. A far tree in a near cell is left out here.
//! - A part of a block of land without a picture is water, or an empty shape before it. The far water is one sheet of its
//!   own, so such a part is left out. A part of far things that is points of light is for the night.
//! - The picture of trees is asked for as [`COLOURS`], and the pictures that a block of land has in its state as [`COLOURS`]
//!   and [`NORMALS`].

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

pub mod choose;
mod loaded;
pub mod settings;
#[cfg(test)]
mod tests;
mod worlds;

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::asset::Assets;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::image::Image;
use bevy::math::{Rect, Vec3Swizzles};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on};
use nvengine_assets::{
    AssetLoader, AssetProblem, AssetReport, AssetSource, GameFiles, LOG_LIMIT, Loads, Model,
};
use nvengine_loop::{RunningGame, Stage};
use nvengine_render::{CameraState, Place};
use nvengine_settings::{Settings, declare};
use nvengine_world::axes::{to_bevy, to_plugin};
use nvengine_world::{CELLS_AROUND, CameraSpace, CameraSystems, Near, Portion, Spot};
use nvsim_scenery::far::far_world;
use nvsim_world::Space;

use choose::{Blocks, Cells, View};
use loaded::Loaded;
pub use loaded::{COLOURS, NORMALS};
use worlds::{FarFilesOf, Worlds};

/// The side of a cell in the unit of a plugin.
const CELL: f32 = nvdata_lod::block::CELL_UNITS;

/// The far land of the worldspace in which the camera is or was.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct FarLand {
    /// The files of the game that everything here is of.
    files: Option<Arc<AssetSource>>,
    /// A thread looks which worldspaces have some.
    looking: Option<Task<Worlds>>,
    worlds: Option<BTreeMap<String, FarFilesOf>>,
    /// The name of the worldspace whose far land is seen, and that land when it has files.
    world: Option<(Arc<str>, Option<Loaded>)>,
    /// The cell from which the distances count.
    middle: Option<[i32; 2]>,
    problems: Vec<AssetProblem>,
}

impl FarLand {
    /// The files that cannot be used, each with whoever provides it. All others are in the picture without them.
    #[must_use]
    pub fn problems(&self) -> &[AssetProblem] {
        &self.problems
    }

    /// The worldspace whose far land would be seen here, when the game has no files for it.
    #[must_use]
    pub fn world_without_files(&self) -> Option<&str> {
        match &self.world {
            Some((name, None)) => Some(name),
            _ => None,
        }
    }

    /// Whether everything is in memory that is needed from here. A loading screen can wait for it.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        let loaded = self.world.as_ref().and_then(|(_, loaded)| loaded.as_ref());
        self.looking.is_none() && loaded.is_none_or(Loaded::is_settled)
    }

    /// The blocks that are in memory.
    #[must_use]
    pub fn there(&self) -> Option<&Blocks> {
        Some(self.world.as_ref()?.1.as_ref()?.there())
    }

    /// What they take on the graphics card, in bytes.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        let loaded = self.world.as_ref().and_then(|(_, loaded)| loaded.as_ref());
        loaded.map_or(0, Loaded::bytes)
    }

    /// Adds files that cannot be used, and tells the run log.
    fn refuse(&mut self, problems: Vec<AssetProblem>) {
        for problem in problems {
            if self.problems.len() < LOG_LIMIT {
                let from = problem.from.as_ref().map(ToString::to_string);
                tracing::warn!(
                    path = problem.path,
                    from,
                    reason = %problem.reason,
                    "a file of the far land is left out"
                );
            }
            self.problems.push(problem);
        }
    }

    /// Looks into the files of the game once, on another thread, and again when they are others.
    fn look(&mut self, files: &Arc<AssetSource>, place: &mut Place) {
        if self
            .files
            .as_ref()
            .is_none_or(|known| !Arc::ptr_eq(known, files))
        {
            self.hide(place);
            let source = Arc::clone(files);
            // The pool is there when Bevy's own plugin made it, and made here otherwise.
            let pool = IoTaskPool::get_or_init(TaskPool::default);
            *self = Self {
                files: Some(Arc::clone(files)),
                looking: Some(pool.spawn(async move { Worlds::find(&source) })),
                ..Self::default()
            };
        }
        if let Some(task) = self.looking.take_if(|task| task.is_finished()) {
            let Worlds { all, problems } = block_on(task);
            self.worlds = Some(all);
            self.refuse(problems);
        }
    }

    /// Nothing of it is in the scene any more. It stays in memory.
    fn hide(&mut self, place: &mut Place) {
        if let Some((_, Some(loaded))) = &mut self.world {
            loaded.hide(place);
        }
    }

    /// Goes to the far land of this name. That of another worldspace is not in memory any more then.
    fn enter(&mut self, name: &Arc<str>, place: &mut Place) -> Option<&mut Loaded> {
        if self.world.as_ref().is_none_or(|(known, _)| known != name) {
            let (files, worlds) = (Arc::clone(self.files.as_ref()?), self.worlds.as_ref()?);
            let found = worlds.get(&name.to_ascii_lowercase());
            let found = found.filter(|world| !world.blocks.files.is_empty());
            if found.is_none() {
                tracing::info!(
                    world = &**name,
                    "no file of the game has far land for this worldspace. `raul lod generate` makes it"
                );
            }
            if found.is_some_and(|world| world.blocks.files.trees.is_empty()) {
                tracing::info!(
                    world = &**name,
                    "no file of the game has far trees for this worldspace, so it has none beyond the near cells. `raul lod \
                     generate` makes them"
                );
            }
            let loaded = found.map(|world| Loaded::new(files, Arc::clone(name), world.clone()));
            self.hide(place);
            self.world = Some((Arc::clone(name), loaded));
            self.middle = None;
        }
        self.world.as_mut()?.1.as_mut()
    }
}

/// Where the camera is, and what is near it.
#[derive(SystemParam)]
struct Eye<'w> {
    space: Res<'w, CameraSpace>,
    camera: Res<'w, CameraState>,
    near: Res<'w, Near>,
    portion: Option<Res<'w, Portion>>,
    settings: Res<'w, Settings>,
}

impl Eye<'_> {
    fn spot(&self) -> Option<Spot> {
        Spot::of(self.space.0?, to_plugin(self.camera.place))
    }

    /// The near cells of the worldspace as they are in this frame. The scene moves them there after this. When it takes in only a
    /// portion of those that are new, the far land stays until the last of them is there.
    fn near(&self) -> Option<Cells> {
        let spot = self
            .spot()
            .filter(|spot| matches!(spot.space, Space::World(_)));
        let around = u32::try_from(self.settings.get(CELLS_AROUND)).unwrap_or(0);
        let is_limited = self.portion.as_ref().is_some_and(|it| it.is_limited());
        let [first, last] = if is_limited {
            self.near.whole_from(spot, around)?
        } else {
            self.near.corners_from(spot, around)?
        };
        Some(Cells {
            first: first.grid,
            last: last.grid,
        })
    }
}

/// Writes the square of the near cells. It runs after whoever moves the camera, so the square is that of this frame.
fn frame(eye: Eye<'_>, mut place: ResMut<'_, Place>) {
    place.near = eye.near().map(square);
}

/// These cells as a square in the axes and the unit of the engine: x to the east and y to the south.
fn square(cells: Cells) -> Rect {
    #[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
    let corner = |[x, y]: [i32; 2]| to_bevy([x as f32 * CELL, y as f32 * CELL, 0.0]).xz();
    let end = cells.last.map(|cell| cell.saturating_add(1));
    Rect::from_corners(corner(cells.first), corner(end))
}

/// Takes in the blocks that are ready.
fn receive(
    models: Res<'_, Assets<Model>>,
    images: Res<'_, Assets<Image>>,
    report: Res<'_, AssetReport>,
    mut far: ResMut<'_, FarLand>,
) {
    if let Some((_, Some(loaded))) = &mut far.world {
        let problems = loaded.receive(&models, &images, &report);
        far.refuse(problems);
    }
}

/// Follows the camera: lets blocks go, asks for others, and shows those that belong in the picture.
fn follow(
    eye: Eye<'_>,
    files: Res<'_, GameFiles>,
    game: Option<Res<'_, RunningGame>>,
    mut models: AssetLoader<'_, Model>,
    mut images: AssetLoader<'_, Image>,
    mut far: ResMut<'_, FarLand>,
    mut place: ResMut<'_, Place>,
) {
    far.look(&files.0, &mut place);
    let spot = eye.spot();
    let world = game.zip(spot).and_then(|(game, spot)| match spot.space {
        Space::World(world) => Some((far_world(game.world().stores().forms(), world)?, spot.grid)),
        Space::Inside(_) => None,
    });
    let Some((world, cell)) = world else {
        // In a room the blocks stay in memory, for the way back.
        far.hide(&mut place);
        far.middle = None;
        return;
    };
    let near = eye.near();
    let (reach, limit) = (
        settings::reach(&eye.settings),
        settings::memory(&eye.settings),
    );
    let middle = far.middle;
    let Some(loaded) = far.enter(&world.name, &mut place) else {
        return;
    };
    // So a camera that goes back and forth over a border changes nothing.
    let middle = middle.map_or(cell, |middle| {
        [0, 1].map(|axis| {
            middle[axis].clamp(cell[axis].saturating_sub(1), cell[axis].saturating_add(1))
        })
    });
    let view = View {
        middle,
        near,
        reach,
    };
    loaded.follow(view, limit, &mut models, &mut images);
    loaded.show(view, &mut place);
    far.middle = Some(middle);
}

/// Writes the far land and the square of the near cells into the scene.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FarSystems;

/// Whether the app has a scene in which something can be shown.
fn has_scene(near: Option<Res<'_, Near>>, place: Option<Res<'_, Place>>) -> bool {
    near.is_some() && place.is_some()
}

/// Adds the settings and the systems of the far land. The build calls it.
///
/// Without the assets of the game nothing is loaded, as in an app that shows no picture.
pub fn register(app: &mut App) {
    declare(app, settings::defs());
    app.init_resource::<FarLand>().add_systems(
        Update,
        (
            frame.run_if(has_scene),
            (receive, follow)
                .chain()
                .run_if(has_scene)
                .run_if(resource_exists::<Loads<Model>>),
        )
            .in_set(FarSystems)
            .after(Stage::Mirror)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
