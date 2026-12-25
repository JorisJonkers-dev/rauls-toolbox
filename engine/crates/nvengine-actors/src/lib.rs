// SPDX-License-Identifier: GPL-3.0-only

//! People in the picture, and the player who sees through the eyes of their own body.
//!
//! - Every person of the simulation has an entity with a [`Person`], which stands and looks between their last two rows.
//!   As long as nobody has a skin, a [`Figure`] stands there.
//! - [`Moving`] says what a person does: they stand, walk, run, are in the air or land.
//! - The picture is seen from the eyes of the player's [`OwnBody`]. Where the player looks is known at once; where the
//!   body is comes from the simulation.
//! - The actions to walk, run, look and jump become one [`Wish`] for each tick, and only that goes to the simulation.
//!
//! [`ActorPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod eyes;
mod figure;
mod own;
mod person;
mod pose;
mod settings;
#[cfg(test)]
mod tests;
mod view;
mod wish;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::transform::components::Transform;
use nvengine_input::declare_actions;
use nvengine_loop::{Stage, follow};
use nvengine_mirror::MirrorPlugin;
use nvengine_render::CameraState;
use nvengine_settings::declare;
use nvsim_actors::rows::person::PersonRow;

pub use figure::{Figure, FigureShapes, Shape};
pub use own::{Me, OwnBody, WishCommand, Wishes};
pub use person::{LooksUp, Person, PersonMirror, PlayedBy};
pub use pose::{Does, FilesOfPeople, MoveFiles, Moving, PersonFiles, PosePlugin, Way};
pub use settings::{FIELD_OF_VIEW, HEIGHT_OF_EYES, INVERTED, MOUSE_SPEED, STICK_SPEED};
pub use wish::Wish;

/// Gives everybody a [`Figure`] but the player whose picture this is, and puts it where the person is.
#[derive(Debug, Clone, Copy, Default)]
pub struct FigurePlugin;

impl Plugin for FigurePlugin {
    fn build(&self, app: &mut App) {
        let stand = stand.after(Stage::Mirror).before(Stage::Present);
        app.init_resource::<Me>().add_systems(Update, stand);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn stand(
    mut commands: Commands<'_, '_>,
    me: Res<'_, Me>,
    people: Query<'_, '_, (Entity, &PlayedBy, &Transform, &LooksUp, Option<&Figure>)>,
) {
    for (entity, player, feet, looks_up, figure) in &people {
        let stands = (player.0 != Some(me.0)).then(|| Figure::of(*feet, looks_up.0));
        match (stands, figure) {
            (Some(new), old) if old != Some(&new) => {
                commands.entity(entity).insert(new);
            }
            (None, Some(_)) => {
                commands.entity(entity).remove::<Figure>();
            }
            _ => {}
        }
    }
}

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
            .init_resource::<OwnBody>()
            .init_resource::<WishCommand>()
            .init_resource::<Wishes>()
            .add_systems(
                Update,
                (
                    own::steer.after(Stage::Input).before(Stage::Step),
                    own::see.after(Stage::Mirror).before(Stage::Present),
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
            .add(FigurePlugin)
            .add(PosePlugin)
            .add(OwnBodyPlugin)
    }
}
