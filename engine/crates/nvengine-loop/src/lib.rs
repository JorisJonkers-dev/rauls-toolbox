// SPDX-License-Identifier: GPL-3.0-only

//! The engine steps the simulation.
//!
//! A frame has four [`Stage`]s, and they are the only order that the crates of the engine share. In
//! [`Stage::Step`] this crate hands the wall time of the frame to the [`RunningGame`], which makes
//! the ticks that are due: none, one or several. What the ticks gave is there for the rest of the
//! frame: the [`Deltas`] of every kind of row that somebody [follows](follow), and in [`Frame`] the
//! events, the answers to commands and how far the frame is between two ticks.
//!
//! A game starts from the [`PluginFiles`] of a launch plan. [`Saves`] writes it to the disk while it
//! goes on.
//!
//! [`LoopPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod ahead;
mod deltas;
mod frame;
mod game;
mod models;
mod played;
mod plugins;
mod records;
mod saves;
mod settings;
#[cfg(test)]
mod testing;

use bevy::app::{App, Last, Plugin, PluginGroup, PluginGroupBuilder, PreUpdate, Update};
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::time::TimePlugin;
use nvengine_settings::declare;
use nvsim_core::SimWorld;
use nvsim_game::{Command, Event};

pub use deltas::{Deltas, Followed, follow};
pub use frame::Frame;
pub use game::{GameLoader, LOG_LIMIT, NoNumberLeft, RunningGame, drop_beside};
pub use nvsim_game::{Roofs, UnreadModels, Walls};
pub use plugins::{PluginFiles, PluginFilesError, PluginProblem};
pub use records::{Described, Records, WorldMap};
pub use saves::{Draws, NotSaved, SaveFolder, SaveReader, Saved, Saves};
pub use settings::{MOST_TICKS_PER_FRAME, TICKS_PER_SECOND};

/// The world of the simulation, to read it.
pub type GameWorld = SimWorld<Command, Event>;

/// The stages of a frame, in their order. A system says in which one it is, and nothing more about
/// the systems of other crates.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// What the player did becomes commands.
    Input,
    /// The simulation makes the ticks that are due. Everything that belongs to one tick happens
    /// here, once per tick.
    Step,
    /// The entities follow the simulation, once per frame, after every tick of it.
    Mirror,
    /// Pictures, sound and menus.
    Present,
}

/// Puts the stages into [`Update`], in their order, and makes the ticks in [`Stage::Step`]. Before them
/// the game gets its two settings, and after them this looks whether a save has ended.
#[derive(Debug, Clone, Copy, Default)]
pub struct StepPlugin;

impl Plugin for StepPlugin {
    fn build(&self, app: &mut App) {
        declare(app, settings::defs());
        let stages = (Stage::Input, Stage::Step, Stage::Mirror, Stage::Present);
        app.init_resource::<Frame>()
            .init_resource::<deltas::Followers>()
            .configure_sets(Update, stages.chain())
            .add_systems(PreUpdate, settings::follow)
            .add_systems(Update, frame::step.in_set(Stage::Step))
            .add_systems(Last, saves::finish);
    }
}

/// The plugin group of this crate, with the clock of Bevy. No other crate of the engine adds that.
#[derive(Debug, Clone, Copy, Default)]
pub struct LoopPlugins;

impl PluginGroup for LoopPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(TimePlugin)
            .add(StepPlugin)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::resource::Resource;
    use bevy::ecs::system::{Res, ResMut};
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::testing::simulation;

    /// Which stages ran, each with the last tick of the game at that moment.
    #[derive(Resource, Default)]
    struct Ran(Vec<(Stage, u64)>);

    fn notes(stage: Stage) -> impl Fn(ResMut<Ran>, Res<RunningGame>) {
        move |mut ran, game| ran.0.push((stage, game.world().tick().0))
    }

    #[test]
    fn the_stages_run_in_their_order_and_the_second_makes_the_ticks() {
        let mut app = App::new();
        let frame = TimeUpdateStrategy::ManualDuration(Duration::from_millis(50));
        app.add_plugins(LoopPlugins)
            .insert_resource(frame)
            .insert_resource(RunningGame::new(simulation(false)))
            .init_resource::<Ran>();
        // Added the other way round.
        for stage in [Stage::Present, Stage::Mirror, Stage::Input] {
            app.add_systems(Update, notes(stage).in_set(stage));
        }
        // No time went by before the first frame.
        app.update();
        app.world_mut().resource_mut::<Ran>().0.clear();
        app.update();
        let ran = &app.world().resource::<Ran>().0;
        let order = [(Stage::Input, 0), (Stage::Mirror, 3), (Stage::Present, 3)];
        assert_eq!(ran[..], order);
    }
}
