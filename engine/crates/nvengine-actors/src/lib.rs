// SPDX-License-Identifier: GPL-3.0-only

//! People in the picture, and the player who sees through the eyes of their own body.
//!
//! - Every person of the simulation has an entity with a [`Person`], which stands and looks between their last two rows.
//! - [`Moving`] says what a person does: they stand, walk, run, are in the air or land. Somebody who has files gets a
//!   [`Posed`] with one place for each bone in this frame. `Figures` of `nvengine-render` gets all of them, each with the
//!   skin and with a plain figure for as long as the skin is not there.
//! - Whoever has fallen down limp has the pose of the simulation instead: [`LimpPlugin`].
//! - [`Bystanders`] are people whom a plugin put somewhere and whom the simulation does not move yet.
//! - The picture is seen from the eyes of the player's [`OwnBody`]. Where the player looks is known at once; where the
//!   body is comes from the simulation. When that answers late, as for a guest, [`MoverOf`] moves the body on until then.
//! - The actions to walk, run, look and jump become one [`Wish`] for each tick, and only that goes to the simulation.
//!
//! [`ActorPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod bystander;
mod eyes;
mod figure;
mod limp;
mod looks;
mod own;
mod person;
mod pose;
mod predict;
mod settings;
#[cfg(test)]
mod tests;
mod view;
mod wish;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use nvengine_input::declare_actions;
use nvengine_loop::{Stage, follow};
use nvengine_mirror::MirrorPlugin;
use nvengine_render::CameraState;
use nvengine_settings::declare;
use nvengine_world::{CameraSpace, CameraSystems};
use nvsim_actors::rows::person::PersonRow;

pub use bystander::{BystanderPlugin, Bystanders};
pub use figure::{Figure, FigurePlugin, FigureShapes};
pub use limp::LimpPlugin;
pub use looks::{LooksPlugin, files_of};
pub use own::{FreeCamera, Me, MoverOf, OwnBody, WishCommand, Wishes};
pub use person::{LooksUp, Person, PersonMirror, PlayedBy};
pub use pose::{Does, FilesOfPeople, MoveFiles, Moving, PersonFiles, PosePlugin, Posed, Rig, Way};
pub use predict::{Mover, Near};
pub use settings::{FIELD_OF_VIEW, HEIGHT_OF_EYES, INVERTED, MOUSE_SPEED, STICK_SPEED};
pub use wish::Wish;

/// The system that makes the [`Wishes`] of a frame and sends them, between the stages `Input` and `Step`. Whoever sends another
/// command for the body of the player, such as one that takes it out of the world, comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WishSystems;

/// Shows the world through the eyes of the player's own body, and turns what the player does into wishes.
#[derive(Debug, Clone, Copy, Default)]
pub struct OwnBodyPlugin;

impl Plugin for OwnBodyPlugin {
    fn build(&self, app: &mut App) {
        declare(app, settings::defs());
        declare_actions(app, wish::actions());
        follow::<PersonRow>(app);
        app.init_resource::<Me>()
            .init_resource::<CameraState>()
            .init_resource::<CameraSpace>()
            .init_resource::<FreeCamera>()
            .init_resource::<OwnBody>()
            .init_resource::<WishCommand>()
            .init_resource::<MoverOf>()
            .init_resource::<Wishes>()
            .add_systems(
                Update,
                (
                    own::steer
                        .in_set(WishSystems)
                        .after(Stage::Input)
                        .before(Stage::Step),
                    (own::hear_back, own::see, own::be_there)
                        .chain()
                        .in_set(CameraSystems)
                        .after(Stage::Mirror)
                        .before(Stage::Present),
                ),
            );
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActorPlugins;

impl PluginGroup for ActorPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(MirrorPlugin::<PersonMirror>::default())
            .add(BystanderPlugin)
            .add(FigurePlugin)
            .add(LimpPlugin)
            .add(LooksPlugin)
            .add(PosePlugin)
            .add(OwnBodyPlugin)
    }
}
