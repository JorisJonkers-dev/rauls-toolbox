// SPDX-License-Identifier: GPL-3.0-only

//! The grass and the flat trees of the cells around the camera.
//!
//! Where grass grows and how it looks is a function of `nvsim-scenery`. Here it is called for the cells that are near enough,
//! on other threads, and its answer becomes [`Place::grasses`]. A tree of a tree record becomes [`Place::trees`], with its own
//! picture, or with the one that it has among the far trees.
//!
//! | File | Holds |
//! | --- | --- |
//! | `meadow.rs` | The grass: which cells have some, and what a tuft is in the scene |
//! | `trees.rs` | The trees: where they stand, and their size |
//! | `bright.rs` | How much brighter the leaves of a tree are than its picture |
//! | `pictures.rs` | Which part of the picture of far trees a kind of tree has, when it has no picture of its own |
//!
//! **How far and how dense** is for the player to say. Whoever draws grass declares the settings [`DISTANCE`] and [`DENSITY`].
//! When nobody draws any, they are not there, and nothing grows.
//!
//! **A tree without a picture** is left out and named in the run log and in [`Plants::trees_without_picture`]. That is one of
//! a mod that has neither, until trees are grown from their files.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod bright;
mod meadow;
mod pictures;
#[cfg(test)]
mod tests;
mod trees;

use std::collections::BTreeSet;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec2;
use nvdata_resolve::FormId;
use nvengine_assets::GameFiles;
use nvengine_loop::{Deltas, RunningGame, Stage, follow as follow_rows};
use nvengine_render::{CameraState, Place};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::{CameraSpace, CameraSystems, Cells, Near};
use nvsim_world::Space;
use nvsim_world::rows::reference::ReferenceRow;

use meadow::{Meadow, Wanted};
use trees::Trees;

/// The setting for how far grass is seen, in metres.
pub const DISTANCE: &str = "graphics.grass-distance";
/// The setting for how dense it grows, in percent of what the files say.
pub const DENSITY: &str = "graphics.grass-density";

/// The plants of the worldspace in which the camera is.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Plants {
    meadow: Meadow,
    trees: Trees,
}

impl Plants {
    /// Whether all grass has grown that is wanted from here, and every tree has its picture. A loading screen can wait for it.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.meadow.is_settled() && self.trees.is_settled()
    }

    /// The records of trees that are not in the scene, because no file has a picture of them.
    #[must_use]
    pub const fn trees_without_picture(&self) -> &BTreeSet<FormId> {
        self.trees.without_picture()
    }
}

/// A whole number of a setting, when somebody declared it.
fn number(settings: &Settings, name: &str) -> f32 {
    match settings.value(name) {
        #[expect(clippy::cast_precision_loss, reason = "it is at most some hundred")]
        Some(SettingValue::Integer(number)) => (*number).max(0) as f32,
        _ => 0.0,
    }
}

/// Forgets everything of a game that is gone, and reads the records of a new one.
fn start(
    references: Res<'_, Deltas<ReferenceRow>>,
    game: Option<Res<'_, RunningGame>>,
    mut plants: ResMut<'_, Plants>,
    mut place: ResMut<'_, Place>,
) {
    if references.start.is_none() {
        return;
    }
    plants.meadow.clear(&mut place);
    plants.trees.clear(&mut place);
    if let Some(game) = game {
        plants.meadow.start(game.world().stores().forms());
    }
}

/// Lets the grass of the cells around the camera grow.
fn grow(
    settings: Res<'_, Settings>,
    space: Res<'_, CameraSpace>,
    camera: Res<'_, CameraState>,
    cells: Res<'_, Cells>,
    game: Option<Res<'_, RunningGame>>,
    mut plants: ResMut<'_, Plants>,
    mut place: ResMut<'_, Place>,
) {
    let wanted = Wanted {
        distance: number(&settings, DISTANCE),
        density: number(&settings, DENSITY) / 100.0,
    };
    let world = space.0.filter(|space| matches!(space, Space::World(_)));
    let from = world.map(|space| (space, Vec2::new(camera.place.x, camera.place.z)));
    let forms = game.as_ref().map(|game| game.world().stores().forms());
    let meadow = &mut plants.meadow;
    meadow.follow(from, wanted, &cells, forms, &mut place);
}

/// Follows the placed trees, and shows those of the near cells.
fn plant(
    references: Res<'_, Deltas<ReferenceRow>>,
    game: Option<Res<'_, RunningGame>>,
    files: Option<Res<'_, GameFiles>>,
    space: Res<'_, CameraSpace>,
    near: Res<'_, Near>,
    mut plants: ResMut<'_, Plants>,
    mut place: ResMut<'_, Place>,
) {
    let Some(game) = game else { return };
    let forms = game.world().stores().forms();
    let trees = &mut plants.trees;
    for delta in references.all() {
        trees.take(delta, forms);
    }
    let world = match space.0 {
        Some(Space::World(world)) => Some(world),
        _ => None,
    };
    let source = files.as_ref().map(|files| &files.0);
    trees.find_pictures(world, forms, source);
    // What a kind looks like can be known from any tree of it, so all of them have to be there first.
    if references.left() > 0 {
        return;
    }
    trees.show(&near, forms, source, &mut place);
}

/// Adds the systems of grass and trees. The build calls it.
pub fn register(app: &mut App) {
    follow_rows::<ReferenceRow>(app);
    app.init_resource::<Plants>().add_systems(
        Update,
        (start, grow, plant)
            .chain()
            .run_if(resource_exists::<Place>)
            .run_if(resource_exists::<CameraSpace>)
            .after(Stage::Mirror)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
