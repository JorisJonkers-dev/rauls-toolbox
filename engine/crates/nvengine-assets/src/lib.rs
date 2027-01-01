// SPDX-License-Identifier: GPL-3.0-only

//! Files of the game as engine assets.
//!
//! [`AssetSource`] opens a file by its path in the game and names the mod that provides it. Which
//! copy wins is the answer of `nvdata-vfs`; nothing in the engine looks for a file by itself.
//! [`AssetLoader`] reads a file on another thread and always gives a handle: a file that is missing
//! or refused gets a placeholder that is made here, and [`AssetReport`] says which file, whose and
//! why.
//!
//! Bevy never sees a path of the game. A `#` or `://` in a path has a meaning for its own loader,
//! and a mod may use them in a name. It sees handles only.
//!
//! [`AssetPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod convert;
mod face;
mod figure;
mod loader;
pub mod material;
mod model;
mod report;
mod source;
mod texture;

use bevy::app::{App, Last, Plugin, PluginGroup, PluginGroupBuilder};
use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::image::ImagePlugin;
use bevy::mesh::MeshPlugin;

pub use convert::{
    ColoursConverter, ConvertCtx, Converter, DdsConverter, EngineAsset, KfConverter,
    LettersConverter, Moving, NifConverter, SEGMENT, ShapesConverter, SkeletonConverter,
    SkinConverter, solid_in_light,
};
pub use face::{FaceColours, FaceShapes};
pub use figure::{
    Animation, Bone, Doubts, Filed, Fit, Found, MAX_BONES, Matcher, Moves, PartFit, Place, Pose,
    Skeleton, SkinnedModel,
};
pub use loader::{AssetLoader, ConverterPlugin, GameFiles, Loads};
pub use material::{DrawnFeatures, Feature, Features, Material};
pub use model::{AlphaUse, Look, Model, ModelParts, Part};
pub use nvdata_nif::motion::{Repeat, TextKey};
use nvengine_world::Portion;
pub use report::{AssetNote, AssetReport, GapCount, Gaps, LOG_LIMIT};
pub use source::{AssetError, AssetProblem, AssetSource, Layers, MAX_FILE, SourceName};
pub use texture::{Edges, TextureKind, bytes_of};

/// The files of the game and the report on them.
#[derive(Debug, Clone, Copy, Default)]
pub struct GameFilesPlugin;

impl Plugin for GameFilesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameFiles>()
            .init_resource::<AssetReport>()
            .init_resource::<DrawnFeatures>()
            .init_resource::<Portion>()
            .add_systems(Last, report::count_the_rest);
    }
}

/// The plugin group of this crate, with the parts of Bevy that hold assets. No other crate of the
/// engine adds those.
#[derive(Debug, Clone, Copy, Default)]
pub struct AssetPlugins;

impl PluginGroup for AssetPlugins {
    fn build(self) -> PluginGroupBuilder {
        let assets = AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..AssetPlugin::default()
        };
        PluginGroupBuilder::start::<Self>()
            .add(assets)
            .add(ImagePlugin::default())
            .add(MeshPlugin)
            .add(GameFilesPlugin)
            // One line for each file format.
            .add(ConverterPlugin::<DdsConverter>::default())
            .add(ConverterPlugin::<LettersConverter>::default())
            .add(ConverterPlugin::<NifConverter>::default())
            .add(ConverterPlugin::<SkeletonConverter>::default())
            .add(ConverterPlugin::<SkinConverter>::default())
            .add(ConverterPlugin::<KfConverter>::default())
            .add(ConverterPlugin::<ShapesConverter>::default())
            .add(ConverterPlugin::<ColoursConverter>::default())
    }
}
