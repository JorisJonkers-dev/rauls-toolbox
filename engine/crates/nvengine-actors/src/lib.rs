// SPDX-License-Identifier: GPL-3.0-only

//! People in the picture.
//!
//! - Every person of the simulation has an entity with a [`Person`], which stands and looks between their last two rows.
//!   As long as nobody has a skin, a [`Figure`] stands there.
//!
//! [`ActorPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod eyes;
mod figure;
mod own;
mod person;
#[cfg(test)]
mod tests;
mod view;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::transform::components::Transform;
use nvengine_loop::Stage;
use nvengine_mirror::MirrorPlugin;

pub use figure::{Figure, FigureShapes, Shape};
pub use own::Me;
pub use person::{LooksUp, Person, PersonMirror, PlayedBy};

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

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct ActorPlugins;

impl PluginGroup for ActorPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(MirrorPlugin::<PersonMirror>::default())
            .add(FigurePlugin)
    }
}
