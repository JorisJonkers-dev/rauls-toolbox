// SPDX-License-Identifier: GPL-3.0-only

//! What is drawn, as plain data.
//!
//! In [`Stage::Present`] the components that the mirrors wrote become one [`SceneFrame`]: the
//! camera, every mesh after the last tick and after the one before it, how far the frame is between
//! the two, and a list of what changed. The [`Renderer`] hands it to the [`RenderBackend`] that is
//! switched on. The frame holds no type of a graphics library, so one backend can take the place of
//! another, and a test reads what is drawn without a graphics card.
//!
//! [`RenderPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod backend;
mod builder;
pub mod digest;
mod figure;
mod frame;
mod ground;
pub mod place;
mod sky;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use nvengine_loop::Stage;

pub use backend::{MaterialModel, OnTheCard, RenderBackend, RenderCaps, Renderer, StillToCome};
pub use builder::{Scene, SceneStage};
pub use figure::{
    FaceNumbers, FigureState, Figures, ModelChanges, PartsOf, PlainPart, Shape, SkinModel,
    SkinState,
};
pub use frame::{CameraState, InstanceId, MeshState, RunningPictures, SceneFrame, Tracked};
pub use ground::{
    CellId, DefaultGround, GroundPoint, GroundState, LandDirections, LandTexture, LayerState,
    QuarterState,
};
pub use place::{Place, PlaceFrame};
pub use sky::{
    AirState, LightState, MilkyWayState, MoonState, Sky, SkyState, StarState, StarlightState,
    SunState, light_of_number,
};

/// Makes the [`Scene`] of a frame out of the game, in [`Stage::Present`]. Whoever begins, ends or stops the game in that stage comes
/// before it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SceneSystems;

/// Makes the [`Scene`] of every frame and hands it to the [`Renderer`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        let present = (builder::build, backend::submit).chain();
        app.init_resource::<CameraState>()
            .init_resource::<DefaultGround>()
            .init_resource::<Figures>()
            .init_resource::<Place>()
            .init_resource::<RunningPictures>()
            .init_resource::<Scene>()
            .init_resource::<Sky>()
            .init_resource::<Renderer>()
            .init_resource::<StillToCome>()
            .configure_sets(Update, SceneSystems.in_set(Stage::Present))
            .add_systems(Update, present.in_set(SceneSystems));
    }
}

/// The plugin group of this crate. It shows what `nvengine-world` puts into the app, so that group
/// has to be there too.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderPlugins;

impl PluginGroup for RenderPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(ScenePlugin)
    }
}
