// SPDX-License-Identifier: GPL-3.0-only

//! What the backend that draws and its parts share.
//!
//! A **part** draws one kind of thing with shaders of its own, such as water, and is a crate of its own. It is a Bevy
//! plugin that reads the [`Scene`](nvengine_render::Scene) and nothing else of the engine. From here it gets five things:
//!
//! - [`SceneCamera`], the mark of the camera through which the scene is seen;
//! - [`PartSystems`], the set in which its systems find the scene of the frame;
//! - [`ViewValues`], what every surface of a place shares, and [`ViewBuffer`], the same on the graphics card, with the piece
//!   of shader that every material calls: `nvengine_wgpu_seam::place`;
//! - [`RoofValues`], what of a place is under a roof, and [`ROOFS`], the same on the graphics card, with
//!   `nvengine_wgpu_seam::roofs` for whoever draws rain or what gets wet;
//! - [`CameraNeeds`], in which it says what it needs of the camera, such as a picture of the [`normals`] or of the [`movement`].
//!
//! It adds its material with [`ReadyMaterialPlugin`], so that nothing is seen a frame late.
//!
//! It finds the lights by their marks, [`SceneSun`] and [`SceneLamp`]. How much of the sun is seen is in [`sun`]. Who puts a
//! texture on the graphics card by itself takes the sampler from [`Samplers`].
//!
//! [`alone`] is an app in which a part draws without the backend, for its tests.
//!
//! [`SeamPlugins`] is this crate's one plugin group. Who adds the renderer adds it, and a part does not.

#![forbid(unsafe_code)]

pub mod alone;
mod beams;
mod camera;
mod light;
mod material;
pub mod mixture;
pub mod movement;
pub mod normals;
pub mod own_light;
pub mod pane;
mod roofs;
mod samplers;
pub mod sun;
mod view;
mod walls;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, PostUpdate, Update};
use bevy::asset::AssetEventSystems;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::pbr::StandardMaterial;
use bevy::pbr::decal::ForwardDecalMaterial;
use bevy::shader::load_shader_library;
use nvengine_loop::Stage;

pub use beams::Beams;
pub use camera::{CameraNeeds, SceneCamera, SharesShadows};
pub use light::{SceneLamp, SceneSun};
pub use material::ReadyMaterialPlugin;
pub use roofs::{ROOFS, RoofValues};
pub use samplers::Samplers;
pub use view::{Sunlight, ViewBuffer, ViewValues};
pub use walls::{WALLS, WallValues};

/// The systems of the parts, in [`Update`]. The scene of this frame is in when they run, and so are its [`ViewValues`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PartSystems;

/// The seam. It has to come after the plugins of Bevy that draw.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeamPlugin;

impl Plugin for SeamPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "beams.wesl");
        load_shader_library!(app, "clouds.wesl");
        load_shader_library!(app, "falloff.wesl");
        load_shader_library!(app, "fog.wesl");
        load_shader_library!(app, "gloss.wesl");
        load_shader_library!(app, "light.wesl");
        load_shader_library!(app, "numbers.wesl");
        load_shader_library!(app, "own_light.wesl");
        load_shader_library!(app, "place.wesl");
        load_shader_library!(app, "roofs.wesl");
        load_shader_library!(app, "surface/bumps.wesl");
        load_shader_library!(app, "walls.wesl");
        load_shader_library!(app, "wet.wesl");
        app.init_resource::<Beams>()
            .init_resource::<CameraNeeds>()
            .init_resource::<ViewValues>()
            .init_resource::<ViewBuffer>()
            .init_resource::<RoofValues>()
            .configure_sets(Update, PartSystems.after(Stage::Present))
            // Whoever draws hears of a changed buffer in these events. What comes after them is drawn a frame late.
            .add_systems(
                PostUpdate,
                (camera::equip, view::send, roofs::send, walls::make_room)
                    .before(AssetEventSystems),
            );
        mixture::add(app);
        // Bevy adds these two by itself.
        material::after_its_textures::<StandardMaterial>(app);
        material::after_its_textures::<ForwardDecalMaterial<StandardMaterial>>(app);
        movement::add(app);
        normals::add(app);
        samplers::add(app);
        sun::add(app);
        walls::add(app);
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeamPlugins;

impl PluginGroup for SeamPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(SeamPlugin)
    }
}
